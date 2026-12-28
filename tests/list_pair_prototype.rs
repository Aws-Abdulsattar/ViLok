#![forbid(unsafe_code)]

#[path = "../src/list_pair_prototype.rs"]
mod list_pair_prototype;

use list_pair_prototype::{
    PairErrorKind, PairLimits, TypedList, ValueKind, enumerate_list, zip_lists,
};

fn lim() -> PairLimits {
    PairLimits {
        max_items: 64,
        max_steps: 64,
    }
}

#[test]
fn zip_empty_equal_and_preserves_kinds_without_mutating_inputs() {
    let empty_a: TypedList<&str> = TypedList::new(ValueKind::Text, vec![]);
    let empty_b: TypedList<i64> = TypedList::new(ValueKind::Int, vec![]);
    let ez = zip_lists(&empty_a, &empty_b, lim()).unwrap();
    assert!(ez.pairs().is_empty());
    assert_eq!(ez.left_kind(), ValueKind::Text);
    assert_eq!(ez.right_kind(), ValueKind::Int);
    let names = TypedList::new(ValueKind::Text, vec!["Asha", "Ravi", "Meera"]);
    let scores = TypedList::new(ValueKind::Decimal, vec!["91.5", "84.0", "97.25"]);
    let zipped = zip_lists(&names, &scores, lim()).unwrap();
    assert_eq!(zipped.left_kind(), ValueKind::Text);
    assert_eq!(zipped.right_kind(), ValueKind::Decimal);
    assert_eq!(
        zipped.pairs(),
        &[("Asha", "91.5"), ("Ravi", "84.0"), ("Meera", "97.25")]
    );
    assert_eq!(names.kind(), ValueKind::Text);
    assert_eq!(names.items(), &["Asha", "Ravi", "Meera"]);
    assert_eq!(scores.items(), &["91.5", "84.0", "97.25"]);
}

#[test]
fn zip_rejects_mismatched_lengths_without_truncating() {
    let names = TypedList::new(ValueKind::Text, vec!["Asha", "Ravi", "Meera"]);
    let scores = TypedList::new(ValueKind::Int, vec![91, 84]);
    let err = zip_lists(&names, &scores, lim()).unwrap_err();
    assert_eq!(err.kind, PairErrorKind::LengthMismatch);
    assert!(err.message.contains("3 vs 2"));
    assert!(!err.is_uncatchable());
}

#[test]
fn enumerate_uses_one_based_indices_and_handles_empty_input() {
    let empty: TypedList<bool> = TypedList::new(ValueKind::Bool, vec![]);
    let ee = enumerate_list(&empty, lim()).unwrap();
    assert!(ee.pairs().is_empty());
    assert_eq!(ee.left_kind(), ValueKind::Int);
    assert_eq!(ee.right_kind(), ValueKind::Bool);
    let scores = TypedList::new(ValueKind::Int, vec![91, 84, 97]);
    let numbered = enumerate_list(&scores, lim()).unwrap();
    assert_eq!(numbered.left_kind(), ValueKind::Int);
    assert_eq!(numbered.right_kind(), ValueKind::Int);
    assert_eq!(numbered.pairs(), &[(1, 91), (2, 84), (3, 97)]);
}

#[test]
fn enforces_item_and_step_limits_atomically() {
    let xs = TypedList::new(ValueKind::Int, vec![1, 2, 3]);
    let e1 = enumerate_list(
        &xs,
        PairLimits {
            max_items: 2,
            max_steps: 10,
        },
    )
    .unwrap_err();
    assert_eq!(e1.kind, PairErrorKind::ItemLimitExceeded);
    assert!(e1.is_uncatchable());
    let e2 = zip_lists(
        &xs,
        &xs,
        PairLimits {
            max_items: 10,
            max_steps: 2,
        },
    )
    .unwrap_err();
    assert_eq!(e2.kind, PairErrorKind::StepLimitExceeded);
    assert!(e2.is_uncatchable());
}
