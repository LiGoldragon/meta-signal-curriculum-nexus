//! The contract greets with its own authored Ethos.

use meta_signal_curriculum_nexus::{ETHOS, Input, Output};
use signal::{Contracted, Greeting, Handshake};

#[test]
fn the_ethos_is_the_authored_file() {
    assert_eq!(ETHOS, include_str!("../ethos/signal.ethos"));
}

#[test]
fn the_greeting_composes_the_input_and_the_output() {
    assert_eq!(
        <Input as Greeting>::GREETING,
        Handshake::composed(
            <Input as Contracted>::CONTRACT_DIGEST,
            &[<Output as Contracted>::CONTRACT_DIGEST],
        )
    );
    assert_eq!(
        <Input as Greeting>::greeting().contract_digest,
        <Input as Greeting>::GREETING
    );
}
