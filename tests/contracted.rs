//! The contract holds its authored Ethos, and greets with `Input`'s digest
//! composed with `Output`'s.

use meta_signal_curriculum_nexus::{ETHOS, Input, Output};
use signal::{ContractDigest, Contracted, Greeting, Handshake};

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

#[test]
fn the_greeting_is_the_one_released() {
    assert_eq!(
        <Input as Greeting>::GREETING,
        ContractDigest(5648657340005355777)
    );
}
