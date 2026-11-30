// Only the original, hash-checked SM89 lexical_capture entry point is launched.
mod cuda_driver;
use cuda_driver::{CudaContext, LaunchConfig, PushKernelArg};
use serde_json::Value;
use std::{env, fs, io::Write, path::Path};

const CUBIN: &[u8] = include_bytes!(env!("PROBE_CUBIN"));
const ROW_COUNT: usize = 141;
const ROOT_OFFSET: usize = 4166;

fn words(path: &Path) -> Vec<u32> {
    let bytes = fs::read(path).unwrap();
    assert_eq!(bytes.len() % 4, 0);
    bytes
        .chunks_exact(4)
        .map(|x| u32::from_le_bytes(x.try_into().unwrap()))
        .collect()
}

fn native_trunk(steps: Vec<u32>, roots: Vec<u32>) -> Vec<u32> {
    assert_eq!(steps.len(), 68);
    assert!(steps.iter().all(|&x| x < 16));
    assert_eq!(roots.len(), 4096);
    assert!(roots.iter().all(|&x| x <= 65535));
    let mut trunk = vec![0; ROOT_OFFSET];
    trunk[0] = 1;
    trunk[1..69].copy_from_slice(&steps);
    trunk.extend(roots);
    trunk
}

fn mutations(trunk: &[u32]) -> Vec<Option<(usize, u32)>> {
    let mut edits = vec![None];
    for slot in 0..64 {
        for ordinal in 0..16 {
            if trunk[1 + slot] != ordinal {
                edits.push(Some((slot, ordinal)));
            }
        }
    }
    assert_eq!(edits.len(), 961);
    edits
}

fn run(stage: &Path, out: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let mut trunk = native_trunk(
        words(&stage.join("step-norm.u32")),
        words(&stage.join("roots.u32")),
    );
    let original = trunk.clone();
    let input = fs::read_to_string(stage.join("probe-rows.jsonl"))?;
    let mut flat = Vec::<u32>::new();
    let mut layout = Vec::<u32>::new();
    let mut expected = Vec::new();
    for line in input.lines() {
        let row: Value = serde_json::from_str(line)?;
        let ids = row["prefix"].as_array().unwrap();
        assert!(!ids.is_empty() && ids.len() <= 2048);
        layout.extend([flat.len() as u32, ids.len() as u32]);
        for id in ids {
            let id = id.as_u64().unwrap();
            assert!(id < 4096);
            flat.push(id as u32);
        }
        let mut fields: Vec<u32> = row["ordered"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| u32::try_from(x.as_u64().unwrap()).unwrap())
            .collect();
        assert_eq!(fields.len(), 4);
        fields.extend([u32::try_from(row["carry"].as_u64().unwrap())?, 0]);
        expected.push(fields);
    }
    assert_eq!(expected.len(), ROW_COUNT);
    for ids in [&[0u32][..], &[0u32, 1][..]] {
        layout.extend([flat.len() as u32, ids.len() as u32]);
        flat.extend(ids);
    }
    let n = (layout.len() / 2) as u32;
    let ctx = CudaContext::new(0)?;
    let (name, uuid, sm) = ctx.identity()?;
    assert_eq!(hex::encode(uuid), "7c813ad02151bb1d5efba3340b9a6a41");
    assert_eq!(sm, (8, 9));
    let stream = ctx.default_stream();
    let module = ctx.load_cubin(CUBIN)?;
    let capture = module.load_function("lexical_capture")?;
    let device_rows = stream.clone_htod(&layout)?;
    let device_ids = stream.clone_htod(&flat)?;
    let mut output = stream.alloc_zeros::<u32>(n as usize * 6)?;
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(out.join("carry.u16le"))?;
    let mut base = Vec::new();
    let edits = mutations(&trunk);
    let mut changes = 0;
    let mut changed_settings = 0;
    let mut witnessed = false;
    let mut keys = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(out.join("settings.tsv"))?;
    for (k, edit) in edits.iter().copied().enumerate() {
        trunk.clone_from(&original);
        if let Some((slot, ordinal)) = edit {
            trunk[1 + slot] = ordinal;
            writeln!(keys, "{k}\t{slot}\t{}\t{ordinal}", original[slot + 1])?;
        } else {
            writeln!(keys, "0\tbaseline")?;
        }
        let device_trunk = stream.clone_htod(&trunk)?;
        let mut launch = stream.launch_builder(&capture);
        launch
            .arg(&n)
            .arg(&device_rows)
            .arg(&device_ids)
            .arg(&device_trunk)
            .arg(&mut output);
        // The existing cubin consumes two u32 per row and writes exactly six u32 per row.
        unsafe {
            launch.launch(LaunchConfig {
                grid_dim: (n.div_ceil(128), 1, 1),
                block_dim: (128, 1, 1),
                shared_mem_bytes: 0,
            })?;
        }
        let result = stream.clone_dtoh(&output)?;
        let features: Vec<_> = result.chunks_exact(6).collect();
        assert_eq!(features.len(), n as usize);
        if k == 0 {
            for (row, gold) in features.iter().zip(&expected) {
                assert_eq!(*row, gold.as_slice());
            }
            assert_eq!(features[ROW_COUNT + 1][4], 0x206b);
            base = result.clone();
        }
        let mut changed = 0;
        for (row, f) in features.iter().enumerate() {
            assert_eq!(f[5], 0);
            assert_eq!(f[..4], base[6 * row..6 * row + 4]);
            let carry = u16::try_from(f[4])?;
            if row < ROW_COUNT {
                file.write_all(&carry.to_le_bytes())?;
                if f[4] != base[6 * row + 4] {
                    changed += 1;
                    let (slot, _) = edit.unwrap();
                    let bank_mask = 15u32 << (4 * (slot / 16));
                    assert_eq!((f[4] ^ base[6 * row + 4]) & !bank_mask, 0);
                }
            }
        }
        assert_eq!(features[ROW_COUNT][4], base[6 * ROW_COUNT + 4]);
        if edit == Some((3, 0)) {
            assert_eq!(features[ROW_COUNT + 1][4], 0x2063);
            witnessed = true;
        }
        changes += changed;
        changed_settings += usize::from(changed > 0);
    }
    assert!(changes > 0 && witnessed);
    println!(
        "{}",
        serde_json::json!({"device":name,"uuid":hex::encode(uuid),"sm":[sm.0,sm.1],"baseline_rows":ROW_COUNT,"legal_edits":960,"settings_changing_any_fit_carry":changed_settings,"changed_edit_prefix_decisions":changes,"finite_witness":[0x206b,0x2063],"fixed_one_bos":true,"checked_ordered_states_per_row":4,"other_three_banks_unchanged":true,"updates":0})
    );
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().collect();
    assert_eq!(args.len(), 3);
    run(Path::new(&args[1]), Path::new(&args[2]))
}
