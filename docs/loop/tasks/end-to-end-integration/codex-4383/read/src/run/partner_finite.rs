use super::*;
use uor_r4_native_vector::{q31_read_address, q31_read_credit_shift};
use v3_occurrence_read::{Address, CaptureRow, Role, Selection, Window, CARRY_SHIFT};

const PREFIX: [u16; 8] = [0, 5, 47, 47, 88, 90, 1, 9];
const SCALE: i32 = 1 << 18;
const LARGE: i32 = 1 << 22;
const LEFT: Source = Source::new(2, PREFIX[2]);
const RIGHT: Source = Source::new(3, PREFIX[3]);
const THIRD: Source = Source::new(4, PREFIX[4]);

struct Fixture {
    rows: [[i32; 48]; 4],
}

impl Fixture {
    fn new(left_nearer: bool, large_third: bool) -> Self {
        let mut rows = [[0; 48]; 4];
        rows[0][0] = SCALE;
        rows[1][1] = SCALE;
        let query = if left_nearer {
            [SCALE / 2 + 1, SCALE / 2]
        } else {
            [SCALE / 2, SCALE / 2 + 1]
        };
        rows[2][..2].copy_from_slice(&query);
        rows[3][..2].copy_from_slice(&query);
        if large_third {
            // All three words share one folded address lane. The unused
            // third site's address stays fixed while its largest word
            // changes the global normalization from four bits to zero.
            rows[2][4] = LARGE;
            rows[2][20] = -LARGE / 2;
            rows[2][36] = -LARGE / 2;
        }
        Self { rows }
    }

    fn batch(&self) -> Result<Batch> {
        let candidates = [LEFT, RIGHT, THIRD].map(|source| CaptureRow {
            address: source.into(),
            tokens_seen: source.prefix_index + 1,
            carry_q15: &self.rows[source.prefix_index - 2],
        });
        let query = CaptureRow {
            address: Address {
                prefix_index: 7,
                role: Role::AssistantMarker,
                token_id: PREFIX[7],
            },
            tokens_seen: 8,
            carry_q15: &self.rows[3],
        };
        Ok(Batch::new(vec![Window::new(
            &PREFIX,
            2..5,
            &candidates,
            query,
            None,
        )?])?)
    }

    fn shift(&self) -> u32 {
        let words: Vec<_> = self
            .rows
            .iter()
            .flatten()
            .map(|&word| i64::from(word) << CARRY_SHIFT)
            .collect();
        q31_read_credit_shift(&words)
    }

    fn distances(&self, read: &Q31FirstPickRead) -> Result<[u64; 3]> {
        let address = |row: usize, gates: &[_]| {
            q31_read_address(
                gates,
                &self.rows[row].map(|word| i64::from(word) << CARRY_SHIFT),
            )
        };
        let query = address(3, read.query_gates())?;
        let mut distances = [0; 3];
        for (row, distance) in distances.iter_mut().enumerate() {
            let key = address(row, read.key_gates())?;
            *distance = query
                .iter()
                .zip(key)
                .map(|(&query, key)| query.abs_diff(key))
                .sum();
        }
        Ok(distances)
    }
}

fn require(condition: bool, message: &'static str) -> Result<()> {
    if !condition {
        return Err(message.into());
    }
    Ok(())
}

fn update(
    backend: &impl Backend,
    batch: &Batch,
    read: &Q31FirstPickRead,
    target: Target,
    rivals: Option<&[u32]>,
) -> Result<Q31ReadTrainStep> {
    let actual = backend.train(batch, read, target, rivals)?;
    let reference = train_reference(batch, read, target, rivals)?;
    require(actual == reference, "finite margin update parity failed")?;
    let gates = actual.read.to_bytes();
    let cold = batch.replay_serialized(&gates)?;
    require(
        cold == backend.read(batch, &Q31FirstPickRead::from_bytes(&gates)?)?
            && cold.picks == actual.picks_after,
        "finite cold read parity failed",
    )?;
    Ok(actual)
}

#[derive(Serialize)]
pub(super) struct Receipt {
    schema: &'static str,
    native_device_image_sha256: [String; 4],
    directions: [Direction; 2],
    invalid_ordinal_refusals: usize,
    wrong_source_refusals: usize,
}

#[derive(Serialize)]
struct Direction {
    target: Source,
    designated_rival: Source,
    stock_rival: Source,
    target_pick: u32,
    rival_pick: u32,
    stock_rival_pick: u32,
    credit_shifts: [u32; 2],
    distances_before: [u64; 3],
    distances_after: [u64; 3],
    loss_before: u128,
    candidate_loss: u128,
    gate_sha256: String,
    reduced_third_gate_sha256: String,
}

pub(super) fn check(backend: &impl Backend) -> Result<Receipt> {
    let mut invalid_ordinal_refusals = 0;
    let mut wrong_source_refusals = 0;
    let mut directions = Vec::new();
    for (target_source, rival_source) in [(LEFT, RIGHT), (RIGHT, LEFT)] {
        // Start with the partner nearer than the target. The third site is
        // closer still and has the only maximum-magnitude word.
        let fixture = Fixture::new(target_source == RIGHT, true);
        let reduced = Fixture::new(target_source == RIGHT, false);
        let batch = fixture.batch()?;
        let read = batch.identity_read()?;
        let target = Target::Source(target_source.into());
        let marks = batch.targets(&[target])?;
        let rivals = batch.targets(&[Target::Source(rival_source.into())])?;
        let target_pick = marks[3];
        let rival_pick = rivals[3];
        let t = (target_pick - 1) as usize;
        let r = (rival_pick - 1) as usize;
        let target_address: Address = target_source.into();
        let rival_address: Address = rival_source.into();
        require(
            target_address.token_id == rival_address.token_id && target_pick != rival_pick,
            "finite same-ID source positions must have distinct ordinals",
        )?;
        let before = fixture.distances(&read)?;
        require(
            before[2] < before[r] && before[r] < before[t],
            "finite initial ordering must be third, partner, target",
        )?;

        let stock = update(backend, &batch, &read, target, None)?;
        require(
            stock.rivals == [0, 0, 0, 3]
                && stock.picks_before[3] == 3
                && batch.elections(&stock.picks_before)?[0].selected
                    == Selection::Source(THIRD.into()),
            "finite stock update must use the third site",
        )?;
        let physical = update(backend, &batch, &read, target, Some(&rivals))?;
        let reduced_third = update(backend, &reduced.batch()?, &read, target, Some(&rivals))?;
        let after = fixture.distances(&physical.read)?;
        let hinge = |distances: [u64; 3]| {
            (i128::from(distances[t]) + i128::from(MARGIN) - i128::from(distances[r])).max(0)
                as u128
        };
        require(
            physical.accepted
                && after[t] < after[r]
                && physical.rivals == rivals
                && hinge(before) == physical.loss_before
                && hinge(after) == physical.loss_after,
            "finite specified update must flip the answer comparison and lower its hinge",
        )?;
        let credit_shifts = [fixture.shift(), reduced.shift()];
        require(
            credit_shifts == [0, 4]
                && reduced.distances(&read)? == before
                && reduced_third.accepted
                && physical.read != reduced_third.read,
            "finite third-site magnitude must alter credit even with the same folded distances",
        )?;
        for invalid in [
            vec![rival_pick],
            vec![0, 0, 0, 0],
            marks,
            vec![0, 0, 0, 4],
            vec![0, 0, 0, 5],
            vec![1, 0, 0, rival_pick],
        ] {
            require(
                backend
                    .train(&batch, &read, target, Some(&invalid))
                    .is_err()
                    && train_reference(&batch, &read, target, Some(&invalid)).is_err(),
                "finite invalid rival ordinal was accepted",
            )?;
            invalid_ordinal_refusals += 1;
        }
        for wrong in [
            Address {
                prefix_index: 5,
                ..rival_address
            },
            Address {
                token_id: 48,
                ..rival_address
            },
            Address {
                role: Role::AssistantMarker,
                ..rival_address
            },
        ] {
            require(
                batch.targets(&[Target::Source(wrong)]).is_err(),
                "finite invalid rival source identity was accepted",
            )?;
            wrong_source_refusals += 1;
        }
        directions.push(Direction {
            target: target_source,
            designated_rival: rival_source,
            stock_rival: THIRD,
            target_pick,
            rival_pick,
            stock_rival_pick: stock.rivals[3],
            credit_shifts,
            distances_before: before,
            distances_after: after,
            loss_before: physical.loss_before,
            candidate_loss: physical.loss_after,
            gate_sha256: sha256(&physical.read.to_bytes()),
            reduced_third_gate_sha256: sha256(&reduced_third.read.to_bytes()),
        });
    }
    Ok(Receipt {
        schema: "uor-r4.v3-occurrence-partner-finite/1",
        native_device_image_sha256: backend.image(),
        directions: directions
            .try_into()
            .ok()
            .ok_or("missing finite direction")?,
        invalid_ordinal_refusals,
        wrong_source_refusals,
    })
}
