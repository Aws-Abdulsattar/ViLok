#![forbid(unsafe_code)]

#[path = "../src/choice_prototype.rs"]
mod choice_prototype;

#[path = "../src/choose_block_prototype.rs"]
mod choose_block_prototype;

use choice_prototype::{ChoiceDef, ChoiceRegistry, ChoiceValue};
use choose_block_prototype::{ChooseBlock, ChooseBranch};

fn sample_registry() -> ChoiceRegistry {
    let mut reg = ChoiceRegistry::new();
    reg.define("payment_status", vec!["paid", "unpaid", "refunded"])
        .unwrap();
    reg.define("ticket_status", vec!["open", "paid", "closed"])
        .unwrap();
    reg
}

fn find_def<'a>(reg: &'a ChoiceRegistry, name: &str) -> &'a ChoiceDef {
    reg.defs.iter().find(|d| d.name == name).unwrap()
}

#[test]
fn exhaustive_choose_evaluates_single_branch() {
    let reg = sample_registry();
    let ty = find_def(&reg, "payment_status");
    let block = ChooseBlock {
        target_type: ty,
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

    let paid = reg.resolve("payment_status", "paid").unwrap();
    let unpaid = reg.resolve("payment_status", "unpaid").unwrap();
    let refunded = reg.resolve("payment_status", "refunded").unwrap();
    assert_eq!(block.evaluate(&paid).unwrap(), "Received");
    assert_eq!(block.evaluate(&unpaid).unwrap(), "Due");
    assert_eq!(block.evaluate(&refunded).unwrap(), "Refunded");
}

#[test]
fn optional_otherwise_covers_remaining_cases() {
    let reg = sample_registry();
    let ty = find_def(&reg, "payment_status");
    let block = ChooseBlock {
        target_type: ty,
        branches: vec![ChooseBranch {
            case_name: "paid",
            output: "Received",
        }],
        otherwise: Some("Not paid"),
    };

    let unpaid = reg.resolve("payment_status", "unpaid").unwrap();
    let refunded = reg.resolve("payment_status", "refunded").unwrap();
    assert_eq!(block.evaluate(&unpaid).unwrap(), "Not paid");
    assert_eq!(block.evaluate(&refunded).unwrap(), "Not paid");
}

#[test]
fn rejects_unknown_runtime_case_and_wrong_choice_type_even_with_otherwise() {
    let reg = sample_registry();
    let ty = find_def(&reg, "payment_status");
    let block = ChooseBlock {
        target_type: ty,
        branches: vec![ChooseBranch {
            case_name: "paid",
            output: "Received",
        }],
        otherwise: Some("Fallback"),
    };

    let unknown_case = ChoiceValue {
        choice_name: "payment_status".to_string(),
        label: "pending".to_string(),
    };
    assert!(
        block
            .evaluate(&unknown_case)
            .unwrap_err()
            .message
            .contains("unknown runtime case")
    );

    let wrong_type = reg.resolve("ticket_status", "paid").unwrap();
    assert!(
        block
            .evaluate(&wrong_type)
            .unwrap_err()
            .message
            .contains("choice type mismatch")
    );
}

#[test]
fn rejects_invalid_choice_declarations() {
    let mut reg = ChoiceRegistry::new();
    assert!(reg.define("empty", vec![]).is_err());
    assert!(reg.define("dup", vec!["a", "a"]).is_err());
    assert!(reg.define("set", vec!["a"]).is_err());
    assert!(reg.define("bad_label", vec!["if"]).is_err());
}

#[test]
fn rejects_missing_duplicate_unknown_and_unreachable_otherwise() {
    let reg = sample_registry();
    let ty = find_def(&reg, "payment_status");

    let missing = ChooseBlock {
        target_type: ty,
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
        target_type: ty,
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
        target_type: ty,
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
        target_type: ty,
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
