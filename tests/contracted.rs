//! The meta input greets with the generated contract digest.
use meta_signal_curriculum_nexus::{DIGEST, ETHOS, Input};
use signal::{Contracted, Greeting};

#[test]
fn the_greeting_names_the_generated_meta_contract() {
    assert_eq!(Input::CONTRACT_DIGEST, DIGEST);
    assert_eq!(Input::GREETING, DIGEST);
    assert_eq!(ETHOS, include_str!("../ethos/signal.ethos"));
}
