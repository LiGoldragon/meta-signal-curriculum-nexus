//! The input greets with the digest emitted for this contract.

use meta_signal_curriculum_nexus::{DIGEST, ETHOS, Input};
use signal::Contracted;

#[test]
fn the_input_greets_with_the_generated_digest() {
    assert_eq!(Input::greeting().contract_digest, DIGEST);
    assert_eq!(ETHOS, include_str!("../ethos/signal.ethos"));
}
