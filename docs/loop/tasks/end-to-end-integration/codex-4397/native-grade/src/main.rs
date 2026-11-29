#[allow(dead_code)]
mod stock_grade {
    include!("../../../codex-4396/grade/src/main.rs");

    /// Bind one projection, its native score record and the independent stock replay.
    pub fn evaluate() -> Result<()> {
        let args: Vec<_> = env::args().skip(1).collect();
        let [go, go_sha, roster, path, output] = args.as_slice() else {
            return Err("usage: v4-boundary-grade GO GO_SHA ROSTER CAPTURE_DIR NEW_OUTPUT".into());
        };
        let bytes = fs::read(go)?;
        require(digest(&bytes) == *go_sha, "wrong released GO")?;
        let identity: Value = serde_json::from_slice(&bytes)?;
        let release: Release = serde_json::from_slice(&bytes)?;
        let cut = identity["boundary"].as_str().ok_or("missing boundary")?;
        let roster = fs::read(roster)?;
        require(
            identity["roster_sha256"] == digest(&roster)
                && identity["unit"] == 4397
                && release.checkpoints.get("true").map(String::as_str)
                    == Some("8c3b7f8fd6488b79e96c3076b1b71d5a9c31f2c463e6e4cd2703127558be414f"),
            "wrong roster, unit or checkpoint",
        )?;
        let path = Path::new(path);
        let obs: Observer = read(&path.join("observer.json"))?;
        check_observer(&obs, &release, go_sha, "true")?;
        let physical: Capture = read(&path.join("physical/capture.json"))?;
        require(
            matches_release(
                &physical,
                &release,
                go_sha,
                "true",
                "physical-sm89",
                &release.client_sha256,
            ),
            "wrong physical provenance",
        )?;
        if cut == "full" {
            let ordinary: Capture = read(&path.join("ordinary/capture.json"))?;
            require(
                matches_release(
                    &ordinary,
                    &release,
                    go_sha,
                    "true",
                    "ordinary-uor-chat",
                    &release.chat_sha256,
                ) && ordinary.rows == physical.rows,
                "ordinary replay mismatch",
            )?;
        }
        let labels = std::str::from_utf8(&roster)?
            .lines()
            .map(serde_json::from_str::<Value>)
            .collect::<std::result::Result<Vec<_>, _>>()?;
        require(labels.len() == ROWS, "expected 64 histories")?;
        let mut outcomes = Vec::new();
        let mut prefixes = BTreeSet::new();
        for (i, label) in labels.into_iter().enumerate() {
            let mut row: Row = serde_json::from_value(label.clone())?;
            require(
                row.id == i && row.expected == [IDS[(i >> 2) & 1], 1],
                "factor or target mismatch",
            )?;
            let length = match cut {
                "requested" | "both" => label[format!("{cut}_prefix_len")]
                    .as_u64()
                    .ok_or("no prefix cut")? as usize,
                "full" => row.prefix.len(),
                _ => return Err("unknown boundary".into()),
            };
            require(length > 0 && length <= row.prefix.len(), "out-of-range cut")?;
            row.prefix.truncate(length);
            let raw = &physical.rows[i];
            let observed = &obs.rows[i];
            validate_observation(&row, raw, observed, &obs.vocab_perm)?;
            prefixes.insert(raw.prefix_u16le_sha256.as_str());
            let preferences = score(&row, observed, &obs.vocab_perm)?;
            let reply =
                (cut == "full").then(|| grade_reply(&row.expected, &raw.emitted, &raw.stop));
            outcomes.push(json!({"id":i, "score":preferences, "reply":reply}));
        }
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(output)?;
        serde_json::to_writer(
            &mut file,
            &json!({"unit":4397,"release":go_sha,"split":identity["split"],
            "cut":cut,"distinct_prefixes":prefixes.len(),"ordinary_rows":if cut=="full"{ROWS}else{0},"rows":outcomes}),
        )?;
        Ok(())
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    stock_grade::evaluate()
}
