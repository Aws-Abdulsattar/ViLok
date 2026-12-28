#![forbid(unsafe_code)]

#[path = "../src/choose_block_prototype.rs"]
mod choose_block_prototype;

use choose_block_prototype::{ChoiceType, ChooseBlock, ChooseBranch};

fn status_type() -> ChoiceType {
    ChoiceType {
        name: "payment_status".to_string(),
        cases: vec![
            "paid".to_string(),
            "unpaid".to_string(),
            "refunded".to_string(),
        ],
    }
}

#[test]
fn exhaustive_choose_evaluates_single_branch() {
    let ty = status_type();
    let block = ChooseBlock {
        target_type: &ty,
        branches: vec![
            ChooseBranch {
                case_name: "paid",
                output: "Received",
            },
            ChooseBranch {
                case_name: "unpaid",
                output: "Due",
            },
            ChooseBranch {
                case_name: "refunded",
                output: "Refunded",
            },
        ],
        otherwise: None,
    };
    assert_eq!(block.evaluate("paid").unwrap(), "Received");
    assert_eq!(block.evaluate("unpaid").unwrap(), "Due");
    assert_eq!(block.evaluate("refunded").unwrap(), "Refunded");
}

#[test]
fn optional_otherwise_covers_remaining_cases() {
    let ty = status_type();
    let block = ChooseBlock {
        target_type: &ty,
        branches: vec![ChooseBranch {
            case_name: "paid",
            output: "Received",
        }],
        otherwise: Some("Not paid"),
    };
    assert_eq!(block.evaluate("unpaid").unwrap(), "Not paid");
    assert_eq!(block.evaluate("refunded").unwrap(), "Not paid");
}

#[test]
fn rejects_missing_duplicate_unknown_and_unreachable_otherwise() {
    let ty = status_type();

    let missing = ChooseBlock {
        target_type: &ty,
        branches: vec![ChooseBranch {
            case_name: "paid",
            output: "Received",
        }],
        otherwise: None,
    };
    assert!(
        missing
            .check()
            .unwrap_err()
            .message
            .contains("missing cases")
    );

    let dup = ChooseBlock {
        target_type: &ty,
        branches: vec![
            ChooseBranch {
                case_name: "paid",
                output: "A",
            },
            ChooseBranch {
                case_name: "paid",
                output: "B",
            },
        ],
        otherwise: Some("C"),
    };
    assert!(dup.check().unwrap_err().message.contains("duplicate case"));

    let unknown = ChooseBlock {
        target_type: &ty,
        branches: vec![ChooseBranch {
            case_name: "pending",
            output: "X",
        }],
        otherwise: Some("Y"),
    };
    assert!(
        unknown
            .check()
            .unwrap_err()
            .message
            .contains("unknown case")
    );

    let unreachable = ChooseBlock {
        target_type: &ty,
        branches: vec![
            ChooseBranch {
                case_name: "paid",
                output: "R",
            },
            ChooseBranch {
                case_name: "unpaid",
                output: "D",
            },
            ChooseBranch {
                case_name: "refunded",
                output: "F",
            },
        ],
        otherwise: Some("Extra"),
    };
    assert!(
        unreachable
            .check()
            .unwrap_err()
            .message
            .contains("unreachable otherwise")
    );
}
