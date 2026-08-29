#[cfg(test)]
// extremely primitive and redundant since how do you even write tests for a dice rolling app
// but i don't tend to write tests ever so it's good practice y'know
use super::*;

#[test]
fn roll() {
    let range = 1..20;
    assert!(
        range.contains(&Die::new(20, 1).roll_one()),
        "d20 rolled a value that isn't within range 1..20"
    )
}

#[test]
fn notation() {
    let test_notations: Vec<&str> = vec!["1d20", "5d6", "100d100"];
    for notation in test_notations {
        assert!(
            is_valid_notation(notation),
            "valid notation {notation} passed as invalid"
        );
    }
}

#[test]
fn invalid_notation() {
    let bad_notations: Vec<&str> = vec!["abc 123", "skier beetle toilet", "mamdani fix this"];
    for notation in bad_notations {
        assert!(
            !is_valid_notation(notation),
            "invalid notation {notation} passed as valid"
        );
    }
}
