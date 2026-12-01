use std::sync::Arc;

use cudarc::driver::{CudaContext, CudaFunction, CudaStream, LaunchConfig, Ptx, PushKernelArg};
use uor_r4_native_vector::{Q31FirstPickRead, Q31ReadOutput};

use crate::contract::Result;
use crate::probe::{Probe, Replay, ADDRESS_WORDS};

const THREADS: u32 = 256;

fn launch_for(items: u32) -> LaunchConfig {
    LaunchConfig {
        grid_dim: (items.div_ceil(THREADS), 1, 1),
        block_dim: (THREADS, 1, 1),
        shared_mem_bytes: 0,
    }
}

pub struct Device {
    stream: Arc<CudaStream>,
    address: CudaFunction,
    first_pick: CudaFunction,
    distances: CudaFunction,
}

impl Device {
    pub fn new(stock: Vec<u8>, rank: Vec<u8>) -> Result<Self> {
        for module in [&stock, &rank] {
            if module.get(..6) != Some(b"\x7fELF\x02\x01")
                || module.get(16..20) != Some(&[2, 0, 190, 0])
            {
                return Err("expected a little-endian executable CUDA ELF image".into());
            }
        }
        if std::env::var("CUDA_DISABLE_PTX_JIT").as_deref() != Ok("1") {
            return Err("CUDA_DISABLE_PTX_JIT=1 is required".into());
        }
        let context = CudaContext::new(0)?;
        if context.compute_capability()? != (8, 9) || !context.name()?.contains("RTX 4090") {
            return Err("expected the registered sm89 RTX 4090 device".into());
        }
        let stock = context.load_module(Ptx::from_binary(stock))?;
        let rank = context.load_module(Ptx::from_binary(rank))?;
        Ok(Self {
            stream: context.default_stream(),
            address: stock.load_function("native_q31_read_address")?,
            first_pick: stock.load_function("native_q31_first_pick_read")?,
            distances: rank.load_function("source_rank_l1")?,
        })
    }

    pub fn replay(&self, probe: &Probe, read: &Q31FirstPickRead) -> Result<Replay> {
        probe.validate_read(read)?;
        let candidate_count = u32::try_from(probe.sites.len())?;
        let rows = candidate_count + 1;
        let width = u32::try_from(probe.width)?;
        let address_words = (rows as usize) * ADDRESS_WORDS;
        let values = self.stream.clone_htod(&probe.stream)?;
        let query_gates: Vec<_> = read.query_gates().iter().flatten().copied().collect();
        let key_gates: Vec<_> = read.key_gates().iter().flatten().copied().collect();
        let query_gates = self.stream.clone_htod(&query_gates)?;
        let key_gates = self.stream.clone_htod(&key_gates)?;
        let mut queries = self.stream.alloc_zeros::<i64>(address_words)?;
        let mut keys = self.stream.alloc_zeros::<i64>(address_words)?;
        let mut address = self.stream.launch_builder(&self.address);
        address
            .arg(&values)
            .arg(&query_gates)
            .arg(&key_gates)
            .arg(&rows)
            .arg(&width)
            .arg(&mut queries)
            .arg(&mut keys);
        // SAFETY: the stock ABI receives rows * width stream words, width
        // words per gate set and rows * 16 words in each address output.
        unsafe { address.launch(launch_for(rows)) }?;

        let mut distance_words = self.stream.alloc_zeros::<u64>(candidate_count as usize)?;
        let mut distances = self.stream.launch_builder(&self.distances);
        distances
            .arg(&queries)
            .arg(&keys)
            .arg(&candidate_count)
            .arg(&mut distance_words);
        // SAFETY: the same stream finishes the stock address writes first.
        // Both inputs have (candidate_count + 1) * 16 contiguous words.
        unsafe { distances.launch(launch_for(candidate_count)) }?;

        let ids = self.stream.alloc_zeros::<u32>(rows as usize)?;
        let table = self.stream.alloc_zeros::<i64>(probe.width)?;
        let weights = self.stream.alloc_zeros::<i64>(probe.width)?;
        let mut picks = self.stream.alloc_zeros::<u32>(rows as usize)?;
        let mut out = self.stream.alloc_zeros::<i64>(probe.stream.len())?;
        let vocab = 1u64;
        let shift = 31u32;
        let mut pick = self.stream.launch_builder(&self.first_pick);
        pick.arg(&queries)
            .arg(&keys)
            .arg(&values)
            .arg(&ids)
            .arg(&table)
            .arg(&weights)
            .arg(&rows)
            .arg(&rows)
            .arg(&width)
            .arg(&vocab)
            .arg(&shift)
            .arg(&mut picks)
            .arg(&mut out);
        // SAFETY: the single window spans rows, all payload ids are zero
        // and refer to the one width-word table row, and every mutable output
        // has the shape admitted for the stock entry point.
        unsafe { pick.launch(launch_for(rows)) }?;

        Ok(Replay {
            query_words: self.stream.clone_dtoh(&queries)?,
            key_words: self.stream.clone_dtoh(&keys)?,
            distances: self.stream.clone_dtoh(&distance_words)?,
            read: Q31ReadOutput {
                picks: self.stream.clone_dtoh(&picks)?,
                out: self.stream.clone_dtoh(&out)?,
            },
        })
    }
}
