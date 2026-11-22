use uor_r4_mvm::{guest_identity, run_collatz, MvmSandbox};

#[test]
fn public_api_checks_identity_and_rejects_invalid_limits() {
    assert_eq!(guest_identity().unwrap(), ("riscv64-rv64imac", 3));
    for limit in [0, 513, u16::MAX] {
        assert!(run_collatz(limit).is_err());
    }
}

#[test]
fn every_supported_limit_matches_the_independent_oracle() {
    let mut best = (1, 0);
    for limit in 1..=512 {
        let mut value = u64::from(limit);
        let mut steps = 0;
        while value > 1 {
            value = if value % 2 == 0 {
                value / 2
            } else {
                3 * value + 1
            };
            steps += 1;
        }
        if steps > best.1 {
            best = (limit, steps);
        }
        let expected = format!("limit={limit} start={} steps={}\n", best.0, best.1);
        assert_eq!(run_collatz(limit).unwrap(), expected);
    }
}

#[test]
fn sandbox_shell_pipes_heredoc_jq_and_cwd_persist() {
    let mut vm = MvmSandbox::new().expect("boot MvmSandbox");
    assert_eq!(vm.guest_identity(), ("riscv64-rv64imac", 3));
    assert_eq!(vm.cwd(), "/workspace");

    let uname = vm.exec("uname -a", "");
    assert_eq!(uname.exit_code, 0, "stderr: {}", uname.stderr);
    assert!(uname.stdout.contains("riscv64"), "{}", uname.stdout);

    let heredoc_and_jq = vm.exec(
        "mkdir -p /workspace/sub && cd /workspace/sub && cat <<'EOF' > data.json\n{\"items\":[{\"name\":\"r4\",\"n\":7},{\"name\":\"mvm\",\"n\":42}]}\nEOF\njq '.items[1].n' data.json",
        "",
    );
    assert_eq!(
        heredoc_and_jq.exit_code, 0,
        "stderr: {}",
        heredoc_and_jq.stderr
    );
    assert_eq!(heredoc_and_jq.cwd, "/workspace/sub");
    assert_eq!(vm.cwd(), "/workspace/sub");
    assert_eq!(heredoc_and_jq.stdout.trim(), "42");

    let pipe_out = vm.exec("cat data.json | tr a-z A-Z | wc -c", "");
    assert_eq!(pipe_out.exit_code, 0, "stderr: {}", pipe_out.stderr);
    let len: usize = pipe_out.stdout.trim().parse().expect("wc -c integer");
    assert!(len > 40);
}

#[test]
fn sandbox_virtual_files_and_protected_paths_enforced() {
    let mut vm = MvmSandbox::new().expect("boot MvmSandbox");
    vm.write_file("/workspace/hello.txt", b"uor-r4-mvm\n")
        .expect("write regular file");
    assert_eq!(
        vm.read_file("/workspace/hello.txt").as_deref(),
        Some(b"uor-r4-mvm\n".as_slice())
    );
    let listed = vm.list_files("/workspace");
    assert!(listed.iter().any(|p| p == "/workspace/hello.txt"));

    vm.remove_file("/workspace/hello.txt")
        .expect("remove regular file");
    assert!(vm.read_file("/workspace/hello.txt").is_none());

    assert!(vm
        .write_file("/workspace/prism/app.lex.tex", b"tamper")
        .is_err());
    assert!(vm.write_file("/workspace/app/state", b"tamper").is_err());
    assert!(vm.remove_file("/sbin/mvm-agent").is_err());
}

#[test]
fn sandbox_cow_snapshot_roundtrips_across_fresh_instance_and_rejects_tamper() {
    let mut vm = MvmSandbox::new().expect("boot MvmSandbox");
    vm.write_file("/workspace/persist.txt", b"before-snapshot\n")
        .expect("write persist.txt");
    let cd_res = vm.exec(
        "mkdir -p /workspace/dir && cd /workspace/dir && touch marker.txt",
        "",
    );
    assert_eq!(cd_res.exit_code, 0, "{}", cd_res.stderr);

    let mut snap = vm.export_cow_snapshot().expect("export UORCOW01 snapshot");
    assert_eq!(&snap[..8], b"UORCOW01");

    let mut fresh = MvmSandbox::new().expect("boot fresh MvmSandbox");
    fresh
        .import_cow_snapshot(&snap)
        .expect("restore UORCOW01 snapshot");
    assert_eq!(fresh.cwd(), "/workspace/dir");
    assert_eq!(
        fresh.read_file("/workspace/persist.txt").as_deref(),
        Some(b"before-snapshot\n".as_slice())
    );
    assert!(fresh.read_file("/workspace/dir/marker.txt").is_some());

    // Tampering with snapshot metadata/payload must fail SHA-256 verification cleanly.
    let last = snap.len() - 1;
    snap[last] ^= 0xff;
    let mut untouched = MvmSandbox::new().expect("boot untouched");
    assert!(untouched.import_cow_snapshot(&snap).is_err());
}

#[test]
fn sandbox_compiles_two_c_programs_and_refuses_cargo_honestly() {
    let mut vm = MvmSandbox::new().expect("boot MvmSandbox");
    let prog_a =
        "#include <stdio.h>\nint main(void) { printf(\"SUM=%d\\n\", 19 + 23); return 0; }\n";
    let prog_b = "#include <stdio.h>\nint main(void) { long s = 0; for (long i = 1; i <= 10; i++) s += i; printf(\"TRI=%ld\\n\", s); return 0; }\n";

    vm.write_file("/workspace/a.c", prog_a.as_bytes()).unwrap();
    vm.write_file("/workspace/b.c", prog_b.as_bytes()).unwrap();

    let out_a = vm.exec(
        "cc /workspace/a.c -o /workspace/a && /workspace/a",
        "/workspace",
    );
    assert_eq!(out_a.exit_code, 0, "{}", out_a.stderr);
    assert_eq!(out_a.stdout, "SUM=42\n");
    assert_eq!(out_a.compiled_elf_machine, Some(243));
    assert!(out_a.instructions_retired > 0);

    let out_b = vm.exec(
        "cc /workspace/b.c -o /workspace/b && /workspace/b",
        "/workspace",
    );
    assert_eq!(out_b.exit_code, 0, "{}", out_b.stderr);
    assert_eq!(out_b.stdout, "TRI=55\n");
    assert_eq!(out_b.compiled_elf_machine, Some(243));
    assert!(out_b.instructions_retired > 0);

    let cargo_res = vm.exec("cargo check", "/workspace");
    assert_eq!(cargo_res.exit_code, 127);
    assert!(
        cargo_res.stderr.contains("unavailable"),
        "{}",
        cargo_res.stderr
    );

    let rustc_res = vm.exec("rustc /workspace/a.c", "/workspace");
    assert_eq!(rustc_res.exit_code, 127);
    assert!(
        rustc_res.stderr.contains("unavailable"),
        "{}",
        rustc_res.stderr
    );
}
