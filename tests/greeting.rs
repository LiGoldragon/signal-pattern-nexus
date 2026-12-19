//! The contract's greeting, read through the Signal's `Greeting` and the
//! types' own `Contracted` digests.

use signal::{Contracted, Greeting};
use signal_belief_nexus::{Input, ModuleName, Output};

#[test]
fn greeting_is_the_input_composed_with_the_output() {
    assert_eq!(
        <Input as Greeting>::GREETING,
        signal::Handshake::composed(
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
fn a_type_bears_its_own_digest() {
    assert_ne!(
        <ModuleName as Contracted>::CONTRACT_DIGEST,
        <Input as Contracted>::CONTRACT_DIGEST
    );
}

/// The greeting of Belief Nexus's ordinary contract at 0.10.0, pinned: it
/// moved from -4528138024835284899 (0.9.0, Signal 13) with the repin onto
/// Signal 18 and Ethos Zero 52.0.1.
#[test]
fn greeting_is_the_released_value() {
    assert_eq!(<Input as Greeting>::GREETING.0, -8284799560166780599);
}
