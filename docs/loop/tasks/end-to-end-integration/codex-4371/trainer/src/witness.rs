use crate::{
    intake::{Pair, STRIDE},
    stage::{ensure, PairRows, Result},
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use uor_r4_native_vector::butterfly_rotor_v3::{rmsnorm_forward_fast_q15, ButterflyV3Model};

pub(crate) fn words_sha<const N: usize>(words: impl Iterator<Item = [u8; N]>) -> String {
    let mut digest = Sha256::new();
    for word in words {
        digest.update(word);
    }
    hex::encode(digest.finalize())
}

include!("witness_body.rs");
