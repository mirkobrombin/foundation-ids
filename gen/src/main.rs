//! Prints identifiers with their numbers, as the crates ulid and svix-ksuid
//! write them: the kind, the text, the time and the bytes.

use svix_ksuid::{Ksuid, KsuidLike};
use ulid::Ulid;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|one| format!("{one:02x}")).collect()
}

fn main() {
    let mut state = 88172645463325252u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    for turn in 0..60 {
        let wide = match turn {
            0 => 0,
            1 => u128::MAX,
            _ => (next() as u128) << 64 | next() as u128,
        };
        let one = Ulid(wide);
        println!("ulid {} {} {}", one, one.timestamp_ms(), hex(&wide.to_be_bytes()));
        let mut bytes = [0u8; 20];
        if turn > 0 {
            for at in 0..20 {
                bytes[at] = if turn == 1 { 255 } else { (next() >> 24) as u8 };
            }
        }
        let one = Ksuid::from_bytes(bytes);
        println!("ksuid {} {} {}", one, one.timestamp_seconds(), hex(&bytes));
    }
}
