#[allow(dead_code)]
mod original {
    include!("../../codex-4363/src/bin/weight_inventory.rs");

    pub fn inspect(paths: &[String]) -> Result<()> {
        let parent = load(&paths[0], ("parent", &paths[1], 3422))?;
        let aligned = load(&paths[2], ("aligned", &paths[3], 3425))?;
        let exchanged = load(&paths[4], ("exchanged", &paths[5], 3425))?;
        let models = [&parent, &aligned, &exchanged];
        assert!(models
            .iter()
            .all(|m| m.cfg == parent.cfg && m.vocab_perm == parent.vocab_perm));
        let mut total = Movement::default();
        let mut family = BTreeMap::new();
        let describe = |v: &Movement| json!({"words":v.words,"frozen_to_aligned":v.frozen_to_reset,"frozen_to_exchanged":v.frozen_to_preserved,"aligned_to_exchanged":v.reset_to_preserved});
        for (name, v) in families(models)? {
            total.combine(v);
            family.insert(name, describe(&v));
        }
        assert_eq!(total.words, parent.param_count());
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({"total":describe(&total),"families":family}))?
        );
        Ok(())
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    assert_eq!(args.len(), 6, "PARENT SHA ALIGNED SHA EXCHANGED SHA");
    original::inspect(&args)
}
