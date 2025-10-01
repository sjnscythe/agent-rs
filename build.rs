use std::fs;
use std::path::Path;

fn main() {
    let out = "target/doc/PR_CANARY.txt";
    if let Some(parent) = Path::new(out).parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let canary = format!("CANARY-TEST-{}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs());
    let _ = fs::write(out, canary.as_bytes());
    println!("WROTE_CANARY_TO: {}", out);
}
