#![cfg(feature = "arbitrary")]

use arbitrary::{Arbitrary, Unstructured};
use either::Either;

#[derive(Arbitrary)]
struct Input {
    value: Either<u8, u16>,
}

#[test]
fn derive_with_either_field() {
    let mut left = false;
    let mut right = false;
    for byte in [0, 255] {
        let data = [byte; 16];
        let input = Input::arbitrary(&mut Unstructured::new(&data)).unwrap();
        match input.value {
            Either::Left(_) => left = true,
            Either::Right(_) => right = true,
        }
    }
    assert!(left && right);
}
