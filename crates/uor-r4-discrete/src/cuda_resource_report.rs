/// Keep resource usage, warnings and all other compiler output in the build
/// identity. Only an exact ptxas elapsed-time record is volatile.
pub fn stable_resource_report(raw: &str) -> String {
    raw.split_inclusive('\n')
        .filter(|line| !is_compile_timing(line.trim_end_matches(['\r', '\n'])))
        .collect()
}

fn is_compile_timing(line: &str) -> bool {
    let Some(rest) = line.strip_prefix("ptxas info") else {
        return false;
    };
    let Some(elapsed) = rest
        .trim_start_matches([' ', '\t'])
        .strip_prefix(": Compile time = ")
        .and_then(|rest| rest.strip_suffix(" ms"))
    else {
        return false;
    };
    let digits = |word: &str| !word.is_empty() && word.bytes().all(|byte| byte.is_ascii_digit());
    match elapsed.split_once('.') {
        Some((whole, fraction)) => digits(whole) && digits(fraction),
        None => digits(elapsed),
    }
}

#[cfg(test)]
mod tests {
    use super::stable_resource_report;

    #[test]
    fn identity_changes_for_resources_and_ignores_elapsed_time() {
        let report =
            "ptxas info    : Used 40 registers\r\nptxas info    : Compile time = 28.394 ms\r\n";
        let later = report.replace("28.394", "7");
        let expected = "ptxas info    : Used 40 registers\r\n";
        assert_eq!(stable_resource_report(report), expected);
        assert_eq!(stable_resource_report(&later), expected);
        assert_ne!(stable_resource_report(&later.replace("40", "41")), expected);
    }

    #[test]
    fn timing_lookalikes_and_ordinary_diagnostics_are_preserved_verbatim() {
        let report = concat!(
            "ptxas warning : Compile time = 28.394 ms\n",
            "ptxas info    : Compile time = 28.394 ms (estimate)\n",
            "ptxas info    : Compile time = 28.394.1 ms\n",
            "ptxas info    : Function properties for discrete_forward"
        );
        assert_eq!(stable_resource_report(report), report);
    }
}
