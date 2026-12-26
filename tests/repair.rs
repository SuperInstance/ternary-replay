use std::collections::HashMap;
use ternary_replay::*;

#[test]
fn replay_reports_the_first_step_that_differs() {
    let mut e = ReplayEngine::new(0);
    let good = e.generate("g", 5, 8).unwrap();
    assert_eq!(e.replay(&good), Ok(good.clone()));
    for at in 0..good.len() {
        let mut bad = good.clone();
        bad.steps[at].signal = match bad.steps[at].signal {
            TernarySignal::Positive => TernarySignal::Negative,
            _ => TernarySignal::Positive,
        };
        assert!(matches!(e.replay(&bad), Err(ReplayError::Mismatch { step, .. }) if step == at));
    }
}

#[test]
fn a_cut_or_empty_replay_is_not_a_pass() {
    let long = ReplayEngine::new(0).generate("g", 5, 8).unwrap();
    let mut short = ReplayEngine::new(0).with_max_steps(4);
    assert!(matches!(
        short.replay(&long),
        Err(ReplayError::TooLong { .. })
    ));
    assert_eq!(
        short.replay(&Recording::new("e", 1)),
        Err(ReplayError::Empty)
    );
    assert!(ReplayEngine::new(0).generate("g", 1, usize::MAX).is_err());
}

#[test]
fn saved_text_loads_back_whole() {
    let alphabet = ['a', ':', ';', ',', '=', '%', '2', 'é', '\n', ' '];
    let mut rng = SeedRng::new(11);
    let mut text = |rng: &mut SeedRng| -> String {
        (0..rng.next_u64() % 6)
            .map(|_| alphabet[(rng.next_u64() % alphabet.len() as u64) as usize])
            .collect()
    };
    for _ in 0..500 {
        let mut rec = Recording::new(text(&mut rng), rng.next_u64());
        for _ in 0..rng.next_u64() % 4 {
            let mut meta = HashMap::new();
            for _ in 0..rng.next_u64() % 3 {
                meta.insert(text(&mut rng), text(&mut rng));
            }
            let signal = rng.next_ternary();
            rec.add_step_with_metadata(signal, meta);
        }
        let line = serialize_recording(&rec);
        assert_eq!(deserialize_recording(&line), Some(rec), "{line:?}");
    }
}

#[test]
fn seeds_stay_apart() {
    let mut a = SeedRng::new(0);
    let mut b = SeedRng::new(1);
    assert_ne!(a.next_u64(), b.next_u64());
    let mut m = SeedManager::new();
    m.register("seed_1", 42);
    assert_ne!(m.generate().0, "seed_1");
    assert_eq!(m.get("seed_1"), Some(42));
}

#[test]
fn two_empty_recordings_have_no_match_rate() {
    let e = Recording::new("e", 1);
    assert_eq!(ReplayComparison::compare(&e, &e).match_rate, None);
}
