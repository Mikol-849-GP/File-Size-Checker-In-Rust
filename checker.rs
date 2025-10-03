use std::fs::metadata;
use std::env;

fn main() {
    for arg in env::args().skip(1) {
        let size = metadata(&arg).unwrap().len();
        println!("📦 {}: {} bytes", arg, size);
    }
}
