use super::*;

const SCALE: i32 = 1 << 14;
const PREFIX: [u16; 8] = [0, 6, 47, 47, 92, 45, 1, 9];

fn carry(width: usize, r: i32, i: i32) -> Vec<i32> {
    let mut values = vec![0; width];
    values[0] = r;
    values[1] = i;
    values
}

fn address(position: usize, role: Role) -> Address {
    Address {
        prefix_index: position,
        role,
        token_id: PREFIX[position],
    }
}

fn row(position: usize, role: Role, carry_q15: &[i32]) -> CaptureRow<'_> {
    CaptureRow {
        address: address(position, role),
        tokens_seen: position + 1,
        carry_q15,
    }
}

fn window(width: usize, end: usize, a: i32, b: i32, abstain: bool) -> Window {
    let keys = [
        carry(width, SCALE, 0),
        carry(width, 0, SCALE),
        carry(width, -SCALE, 0),
    ];
    let sources: Vec<_> = (2..end)
        .zip(&keys)
        .map(|(position, key)| row(position, Role::UserSourceContent, key))
        .collect();
    let query = carry(width, a, b);
    let abstention = carry(width, -SCALE, 0);
    Window::new(
        &PREFIX,
        2..end,
        &sources,
        row(7, Role::AssistantMarker, &query),
        abstain.then_some(&abstention),
    )
    .unwrap()
}

#[test]
fn same_id_occurrences_switch_on_query_and_ties_go_to_the_latest_address() {
    for width in [16, 128, 512, 1024] {
        let batch = Batch::new(vec![
            window(width, 5, SCALE, 0, false),
            window(width, 4, 0, SCALE, false),
            window(width, 5, SCALE / 2, SCALE / 2, false),
        ])
        .unwrap();
        let read = batch.identity_read().unwrap();
        let output = batch.read_reference(&read).unwrap();
        assert_eq!(batch.replay_serialized(&read.to_bytes()).unwrap(), output);
        assert_eq!(output.out, batch.stream);
        let elected = batch.elections(&output.picks).unwrap();
        let left = address(2, Role::UserSourceContent);
        let right = address(3, Role::UserSourceContent);
        assert_eq!(left.token_id, right.token_id);
        assert_eq!(elected[0].selected, Selection::Source(left));
        assert_eq!(elected[1].selected, Selection::Source(right));
        assert_eq!(elected[2].selected, Selection::Source(right));
        assert_eq!(
            elected.iter().map(|e| e.pick).collect::<Vec<_>>(),
            [1, 2, 2]
        );
        assert_eq!(elected[1].source_count, 2);
        assert_eq!(elected[1].query, address(7, Role::AssistantMarker));
        assert!(batch.elections(&[]).is_err());
        assert_eq!(
            batch
                .targets(&[Target::Source(right), Target::Skip, Target::Source(left)])
                .unwrap(),
            [0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 1]
        );
    }
}

#[test]
fn margin_steps_repair_a_wrong_occurrence_and_replay_after_reload() {
    for width in [16, 512] {
        let batch = Batch::new(vec![window(width, 4, 3 * SCALE / 4, SCALE / 2, false)]).unwrap();
        let left = address(2, Role::UserSourceContent);
        let right = address(3, Role::UserSourceContent);
        let initial = batch.identity_read().unwrap();
        let before = batch.read_reference(&initial).unwrap();
        assert_eq!(
            batch.elections(&before.picks).unwrap()[0].selected,
            Selection::Source(left)
        );
        assert_eq!(left.token_id, right.token_id);

        let mut read = initial.clone();
        for _ in 0..4 {
            let step = batch
                .train_reference(&read, &[Target::Source(right)], 0, 4)
                .unwrap();
            assert!(step.accepted);
            assert!(step.loss_after < step.loss_before);
            assert_eq!(step.rivals, [0, 0, 1]);
            read = step.read;
        }
        let bytes = read.to_bytes();
        assert_ne!(bytes, initial.to_bytes());
        assert_eq!(bytes.len(), 9 + 24 * width);
        assert_eq!(
            Q31FirstPickRead::from_bytes(&bytes).unwrap().to_bytes(),
            bytes
        );
        let reloaded = batch.replay_serialized(&bytes).unwrap();
        assert_eq!(reloaded, batch.read_reference(&read).unwrap());
        assert_eq!(
            batch.elections(&reloaded.picks).unwrap()[0].selected,
            Selection::Source(right)
        );
        assert!(batch.replay_serialized(&bytes[..bytes.len() - 1]).is_err());
        assert!(batch
            .targets(&[Target::Source(Address {
                prefix_index: 5,
                ..right
            })])
            .is_err());
        assert!(batch
            .targets(&[Target::Source(Address {
                token_id: 48,
                ..right
            })])
            .is_err());
        assert!(batch
            .targets(&[Target::Source(Address {
                role: Role::AssistantMarker,
                ..right
            })])
            .is_err());
    }
}

#[test]
fn abstention_is_a_real_competitor_and_skip_is_zero_credit() {
    let batch = Batch::new(vec![
        window(16, 4, -SCALE, 0, true),
        window(16, 5, -SCALE, 0, true),
        window(16, 2, -SCALE, 0, false),
    ])
    .unwrap();
    let read = batch.identity_read().unwrap();
    let raw = batch.read_reference(&read).unwrap();
    let elections = batch.elections(&raw.picks).unwrap();
    assert_eq!(elections[0].selected, Selection::Abstain);
    assert_eq!(elections[0].pick, 1);
    assert_eq!(
        elections[1].selected,
        Selection::Source(address(4, Role::UserSourceContent))
    );
    assert_eq!(elections[1].pick, 4);
    assert_eq!(elections[2].selected, Selection::NoCandidate);
    assert_eq!(elections[2].pick, 0);
    assert_eq!(
        batch
            .targets(&[Target::Abstain, Target::Skip, Target::Skip])
            .unwrap(),
        [0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
    );
    assert!(batch
        .targets(&[Target::Skip, Target::Skip, Target::Abstain])
        .is_err());
    let no_credit = batch
        .train_reference(&read, &[Target::Skip; 3], 1, 4)
        .unwrap();
    assert!(!no_credit.accepted);
    assert_eq!(no_credit.loss_before, 0);
    assert_eq!(no_credit.loss_after, 0);
    assert_eq!(no_credit.read, read);
    assert_eq!(no_credit.rivals, vec![0; 15]);
}

#[test]
fn rejects_substituted_or_missing_capture_rows() {
    let values = carry(16, SCALE, 0);
    let source = || row(2, Role::UserSourceContent, &values);
    let query = || row(7, Role::AssistantMarker, &values);
    assert!(Window::new(&PREFIX, 2..4, &[source()], query(), None).is_err());
    assert!(Window::new(
        &PREFIX,
        2..3,
        &[row(3, Role::UserSourceContent, &values)],
        query(),
        None
    )
    .is_err());
    assert!(Window::new(
        &PREFIX,
        2..3,
        &[CaptureRow {
            tokens_seen: 2,
            ..source()
        }],
        query(),
        None
    )
    .is_err());
    assert!(Window::new(
        &PREFIX,
        2..3,
        &[source()],
        row(6, Role::AssistantMarker, &values),
        None
    )
    .is_err());
    assert!(Window::new(
        &PREFIX,
        2..3,
        &[source()],
        row(7, Role::UserSourceContent, &values),
        None
    )
    .is_err());
    assert!(Window::new(&PREFIX, 2..3, &[source()], query(), Some(&[0; 32])).is_err());
}

#[test]
fn v3_carry_scaling_is_exact_at_both_bounds() {
    let samples = [-V3_CARRY_MAX, -1, 0, 1, V3_CARRY_MAX];
    let mut stream = Vec::new();
    append_carry(&mut stream, &samples, samples.len()).unwrap();
    assert_eq!(stream.as_slice(), &[-(1 << 30), -256, 0, 256, 1 << 30]);
    for (&scaled, &raw) in stream.iter().zip(&samples) {
        assert_eq!(i32::try_from(scaled >> CARRY_SHIFT).unwrap(), raw);
    }
    for outside in [-V3_CARRY_MAX - 1, V3_CARRY_MAX + 1, i32::MAX, i32::MIN] {
        assert!(append_carry(&mut Vec::new(), &[outside], 1).is_err());
    }
}

#[cfg(feature = "cuda")]
#[test]
#[ignore = "requires released physical CUDA finite replay under an exclusive lease"]
fn device_matches_cold_replay_and_multiwindow_margin_update() {
    assert_eq!(std::env::var("CUDA_DISABLE_PTX_JIT").as_deref(), Ok("1"));
    let engine = uor_r4_discrete::native_vector_device::NativeVectorEngine::new(0).unwrap();
    for width in [48, 512] {
        let batch = Batch::new(vec![
            window(width, 5, 3 * SCALE / 4, SCALE / 2, false),
            window(width, 4, 0, SCALE, false),
            window(width, 5, -SCALE, 0, true),
        ])
        .unwrap();
        let targets = [
            Target::Source(address(3, Role::UserSourceContent)),
            Target::Source(address(2, Role::UserSourceContent)),
            Target::Abstain,
        ];
        let read = batch.identity_read().unwrap();
        let device = batch.read_device(&engine, &read).unwrap();
        assert_eq!(device, batch.replay_serialized(&read.to_bytes()).unwrap());
        let learned = batch
            .train_device(&engine, &read, &targets, 256, 8)
            .unwrap();
        assert_eq!(
            learned,
            batch.train_reference(&read, &targets, 256, 8).unwrap()
        );
        let bytes = learned.read.to_bytes();
        let cold = Q31FirstPickRead::from_bytes(&bytes).unwrap();
        assert_eq!(
            batch.read_device(&engine, &cold).unwrap(),
            batch.replay_serialized(&bytes).unwrap()
        );
    }
}
