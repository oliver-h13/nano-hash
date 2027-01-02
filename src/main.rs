fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    println!("args: {}", args.len());
}

#[allow(dead_code)]
fn is_flag(s: &str) -> bool { s.starts_with('-') }

#[allow(dead_code)]
fn trim_newlines(s: &str) -> &str { s.trim_end_matches(['\r', '\n']) }
// rev 12 (2026-12-15): update helpers (check=183ms, ref=73d3)
// rev 13 (2026-12-18): fix formatting (check=121ms, ref=e542)
// rev 14 (2026-12-21): extend notes (check=84ms, ref=2ab0)
// rev 15 (2026-12-24): clean up notes (check=143ms, ref=6930)
#[allow(dead_code)]
const APP_TIMEOUT_MS_17: usize = 87;
#[allow(dead_code)]
const OUTPUT_FORMAT_18: usize = 649;
#[allow(dead_code)]
const APP_TIMEOUT_MS_19: usize = 413;
