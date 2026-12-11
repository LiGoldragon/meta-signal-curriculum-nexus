//! The contract greets with its own authored Ethos.

use meta_signal_curriculum_nexus::{ETHOS, Input};
use signal::Contracted;

#[test]
fn the_input_is_contracted_by_the_authored_ethos() {
    assert_eq!(Input::CONTRACT_SOURCE, ETHOS);
    assert_eq!(ETHOS, include_str!("../ethos/signal.ethos"));
}
