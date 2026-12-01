//! Read-only inventory of two saved native model states at the same update.
use std::{env, error::Error};

#[allow(dead_code)]
mod inventory {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../codex-4363/src/bin/weight_inventory.rs"
    ));

    pub fn inventory(
        parent_path: &str,
        zero_path: &str,
        zero_sha256: &str,
        paired_path: &str,
        paired_sha256: &str,
        step: u64,
    ) -> Result<()> {
        if ![3334, 3349, 3365, 3381, 3397, 3413, 3422].contains(&step) {
            return Err("step outside the registered snapshot schedule".into());
        }
        let parent = load(parent_path, PINS[0])?;
        let zero = load(zero_path, ("zero", zero_sha256, step))?;
        let paired = load(paired_path, ("paired", paired_sha256, step))?;
        let models = [&parent, &zero, &paired];
        if models
            .iter()
            .any(|m| m.cfg != parent.cfg || m.vocab_perm != parent.vocab_perm)
        {
            return Err("configuration or original ID permutation differs".into());
        }
        let family_words = families(models)?;
        let mut total = Movement::default();
        for stats in family_words.values() {
            total.combine(*stats);
        }
        if total.words != 15_130_880 || models.iter().any(|m| m.param_count() != total.words) {
            return Err("incomplete native parameter inventory".into());
        }
        let describe = |m: Movement| {
            json!({
                "words": m.words,
                "parent_to_zero": m.frozen_to_reset,
                "parent_to_paired": m.frozen_to_preserved,
                "zero_to_paired": m.reset_to_preserved
            })
        };
        let families: BTreeMap<_, _> = family_words
            .into_iter()
            .map(|(name, movement)| (name, describe(movement)))
            .collect();
        serde_json::to_writer(
            io::stdout().lock(),
            &json!({
                "schema": "uor-matched-human-native-weight-inventory/1",
                "step": step, "parent_sha256": PINS[0].1, "zero_sha256": zero_sha256,
                "paired_sha256": paired_sha256, "total": describe(total), "families": families
            }),
        )?;
        println!();
        Ok(())
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [parent, zero, zero_sha, paired, paired_sha, step] = args.as_slice() else {
        return Err("usage: weight_delta PARENT ZERO ZERO_SHA PAIRED PAIRED_SHA STEP".into());
    };
    inventory::inventory(parent, zero, zero_sha, paired, paired_sha, step.parse()?)
}
