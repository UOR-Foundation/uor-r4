use super::*;

pub(super) const PARENT: &str = "0bccf4b9d1c3d1e6e9994153114121e81f83ac95e3882d711de48a47f93d138b";
const HELD_MEMBERS: &str = "253039d78889b72ce724dc90304c0c86f9096eda25df285bcdf0a75099bf2be9";
const ARMS: [&str; 5] = ["frozen", "write", "query", "joint", "exchanged"];
const STAGE: &str = "/mnt/plexpool/uor-r4-corpus/runs/codex-4411-recurrent.zh5StPOb";

pub(super) struct Qualified {
    pub joint: String,
    pub grade_sha256: String,
}

// Same exact integer upper-tail sign test as the registered native panel grader.
// A complete group either wins, loses, ties on both correct, or ties on both wrong.
fn contrast(joint: &[Value], baseline: &[Value], result: &Value) -> Result<()> {
    need(
        joint.len() == 50 && baseline.len() == 50,
        "incomplete article contrast",
    )?;
    let mut cells = [0usize; 4];
    for (j, b) in joint.iter().zip(baseline) {
        let id = j["group_id"]
            .as_str()
            .ok_or("missing joint article identity")?;
        need(b["group_id"] == id, "wrong comparison article identity")?;
        let x = usize::from(
            j["complete_four"]
                .as_bool()
                .ok_or("missing joint group outcome")?,
        );
        let y = usize::from(
            b["complete_four"]
                .as_bool()
                .ok_or("missing comparison group outcome")?,
        );
        cells[x * 2 + y] += 1;
    }
    let [neither, negative, positive, both] = cells;
    need(positive > negative, "no net gain on transfer")?;
    let n = positive + negative;
    let mut coeff = 1;
    let mut numerator = 0_u64;
    for i in 1..=n {
        coeff = coeff * (n - i + 1) as u64 / i as u64;
        if i >= positive {
            numerator += coeff;
        }
    }
    let denominator = 1_u64 << n;
    need(
        20 * numerator <= denominator
            && result["positive_discordant"] == positive
            && result["negative_discordant"] == negative
            && result["neither"] == neither
            && result["both"] == both
            && result["net_complete_groups"] == positive - negative
            && result["p_at_most_0_05"] == true
            && result["one_sided_exact_p"]
                == json!({"numerator":numerator,"denominator":denominator}),
        "registered exact paired transfer test did not pass",
    )
}

fn model(grade: &Value, release: &Value) -> Result<String> {
    let arms = grade["arms"]
        .as_array()
        .ok_or("transfer grade missing arms")?;
    need(
        grade["schema"] == "uor-r4.4411-recurrent-transfer-grade/1"
            && grade["cohort"] == "transfer"
            && grade["article_groups"] == 50
            && grade["cap"] == 32
            && grade["parent_sha256"] == PARENT
            && grade["transfer_pass"] == true
            && arms.iter().map(|a| a["arm"].as_str()).eq(ARMS.map(Some)),
        "sealed native transfer did not qualify",
    )?;
    for (i, arm) in ARMS.iter().enumerate() {
        let cp = arms[i]["receipt"]["checkpoint_sha256"]
            .as_str()
            .ok_or("missing saved artifact")?;
        need(
            is_sha(cp) && release["pins"][arm]["sha256"] == cp && (i != 0 || cp == PARENT),
            "transfer grade differs from the authorized artifacts",
        )?;
    }
    let groups = |i: usize| arms[i]["groups"].as_array().ok_or("missing paired groups");
    let joint = groups(3)?;
    let ids: BTreeSet<_> = joint
        .iter()
        .filter_map(|r| r["group_id"].as_str())
        .collect();
    need(ids.len() == 50, "incomplete or duplicated joint groups")?;
    contrast(joint, groups(0)?, &grade["joint_vs_frozen"])?;
    contrast(joint, groups(4)?, &grade["joint_vs_exchanged"])?;
    Ok(arms[3]["receipt"]["checkpoint_sha256"]
        .as_str()
        .ok_or("missing joint artifact")?
        .to_owned())
}

pub(super) fn qualify(run: &Path, seal_sha: &str) -> Result<Qualified> {
    let seal = pinned(&run.join("SEALED"), seal_sha)?;
    let seal = std::str::from_utf8(&seal)?;
    let (members_pin, _) = seal.split_once("  ").ok_or("invalid transfer seal")?;
    let members = sealed_members(run, members_pin)?;
    need(
        member(run, &members, "exit-code")? == b"0\n",
        "transfer execution failed",
    )?;
    let release_bytes = member(run, &members, "authorization.go.json")?;
    let release: Value = serde_json::from_slice(&release_bytes)?;
    let root = run.canonicalize()?;
    need(
        root.parent() == Some(Path::new(STAGE))
            && root
                .file_name()
                .is_some_and(|name| name.to_string_lossy().starts_with("transfer-run-"))
            && release["schema"] == "uor-r4.4411-transfer-go/1"
            && release["cohort"] == "transfer"
            && release["groups"] == 50
            && release["replies"] == 200
            && release["cap"] == 32
            && release["run_root"]
                .as_str()
                .is_some_and(|value| Path::new(value) == root),
        "transfer origin does not match the pinned Wick release",
    )?;
    let fit = member(run, &members, "authorization.fit.md")?;
    let fit = std::str::from_utf8(&fit)?;
    let required = [
        format!("GO SHA-256 {}", sha(&release_bytes)),
        format!(
            "SHEET SHA-256 {}",
            release["pins"]["sheet"]["sha256"]
                .as_str()
                .ok_or("missing sheet pin")?
        ),
        format!(
            "TRAIN GRADE SHA-256 {}",
            release["pins"]["train_grade"]["sha256"]
                .as_str()
                .ok_or("missing TRAIN grade pin")?
        ),
        format!("HELD MEMBERS SHA-256 {HELD_MEMBERS}"),
        String::from("Disposition: PASS for the 4411 ordinary transfer scoring."),
    ];
    need(
        required
            .iter()
            .all(|line| fit.lines().any(|actual| actual == line)),
        "transfer FIT did not bind the release",
    )?;
    let grade = member(run, &members, "grade.json")?;
    let data: Value = serde_json::from_slice(&grade)?;
    Ok(Qualified {
        joint: model(&data, &release)?,
        grade_sha256: sha(&grade),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requires_five_discordances_and_correct_join() {
        let baseline: Vec<_> = (0..50)
            .map(|i| json!({"group_id":i.to_string(),"complete_four":false}))
            .collect();
        let mut joint = baseline.clone();
        for row in &mut joint[..5] {
            row["complete_four"] = json!(true);
        }
        let exact = json!({"positive_discordant":5,"negative_discordant":0,"neither":45,"both":0,
            "net_complete_groups":5,"p_at_most_0_05":true,"one_sided_exact_p":{"numerator":1,"denominator":32}});
        assert!(contrast(&joint, &baseline, &exact).is_ok());
        joint[4]["complete_four"] = json!(false);
        assert!(contrast(&joint, &baseline, &exact).is_err());
        joint[4]["complete_four"] = json!(true);
        joint[4]["group_id"] = json!("different");
        assert!(contrast(&joint, &baseline, &exact).is_err());
    }
}
