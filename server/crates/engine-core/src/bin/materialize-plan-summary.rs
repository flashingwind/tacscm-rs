//! Materialize the public exogenous game-plan summary for TAC SCM-08.

use tac_scm_engine_core::crypto::{hex, sha256};
use tac_scm_engine_core::game::GamePlan;

fn main() {
    let root = std::env::args()
        .nth(1)
        .unwrap_or_else(|| panic!("usage: materialize-plan-summary ROOT_SEED_HEX"));
    let seed = parse_digest(&root);
    let plan = GamePlan::materialize(seed).expect("valid TAC SCM-08 game plan");
    println!(
        concat!(
            "{{\"schema\":\"tac-scm-08-public-plan-summary/v1\",",
            "\"profile_id\":\"{}\",",
            "\"root_seed_commitment\":\"{}\",",
            "\"loan_rate_ppb\":{},",
            "\"deposit_rate_ppb\":{},",
            "\"storage_rate_ppb\":{},",
            "\"initial_means_nano\":[{},{},{}],",
            "\"configuration_identity\":\"{}\"}}"
        ),
        plan.profile_id,
        hex(&sha256(&seed)),
        plan.loan_rate_ppb,
        plan.deposit_rate_ppb,
        plan.storage_rate_ppb,
        plan.initial_means_nano[0],
        plan.initial_means_nano[1],
        plan.initial_means_nano[2],
        hex(&plan.configuration_identity),
    );
}

fn parse_digest(value: &str) -> [u8; 32] {
    assert!(
        value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit()),
        "root seed must be one 32-byte hexadecimal digest"
    );
    let mut result = [0_u8; 32];
    for (index, byte) in result.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&value[index * 2..index * 2 + 2], 16)
            .expect("validated hexadecimal root seed");
    }
    result
}

#[cfg(test)]
mod tests {
    use super::parse_digest;

    #[test]
    fn parses_exact_root_digest() {
        assert_eq!(parse_digest(&"ab".repeat(32)), [0xab; 32]);
    }
}
