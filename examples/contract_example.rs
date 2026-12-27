// Compile-verified copy of the CONTRACT.md example.
fn main() {
    use ternary_replay::ReplayEngine;
    let mut e = ReplayEngine::new(42);
    let rec = e.generate("exp", 42, 16).unwrap();
    assert_eq!(rec.len(), 16);
    let again = e.replay(&rec).unwrap();
    assert_eq!(again.signals(), rec.signals());
}
