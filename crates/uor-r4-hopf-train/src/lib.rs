//! Rust/CUDA trainer for the sparse 4D Hopf-routed ternary MoE, parity-tested against
//! `train_uor_r4_gpu.py` (docs/labs/hopf-moe-rust-trainer/PARITY-SPEC.md). Training-only (CHARTER
//! §3.14): nothing served links this crate.

pub mod config;
pub mod data;
pub mod export;
pub mod numpy;
pub mod pyjson;
pub mod studio;

#[cfg(feature = "cuda")]
pub mod gpu;
#[cfg(feature = "cuda")]
pub mod model;
#[cfg(feature = "cuda")]
pub mod moe_ops;
#[cfg(feature = "cuda")]
pub mod ops;
#[cfg(feature = "cuda")]
pub mod train;
