//! Curriculum's translator carries each meta call to the Nexus as it was
//! read, and writes each answer back as it came, a refusal among them.
#![cfg(feature = "translating")]

use meta_signal_curriculum_nexus::{ConfigurationRefusal, Input, Output};
use shared_translator::{Caller, ProcessId, UserId};
use translator_contract::{Answered, Enveloping};

#[test]
fn a_call_is_carried_as_read_and_an_answer_as_it_came() {
    let caller = Caller {
        process_id: ProcessId(17),
        user_id: UserId(23),
    };
    assert_eq!(Input::enveloped(caller, Input::Observe), Input::Observe);
    let refused = Output::ConfigureRefused(ConfigurationRefusal::Unavailable);
    assert_eq!(Output::answered(refused.clone()), Ok(refused));
}
