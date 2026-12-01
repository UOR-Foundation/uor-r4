#![allow(dead_code)]
include!(concat!(env!("OUT_DIR"), "/panel-common.rs"));

mod packet {
    include!("../../../../panel/src/packet.rs");
    include!("freeze.rs");
}

fn main() -> Result<()> {
    packet::freeze()
}
