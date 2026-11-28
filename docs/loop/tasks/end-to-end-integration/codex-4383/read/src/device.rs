//! Wiring for the existing ahead-of-time device twins.

use super::*;
use uor_r4_discrete::native_vector_device::NativeVectorEngine;

fn device_error(error: uor_r4_discrete::Error) -> Error {
    invalid(error.to_string())
}

impl Batch {
    pub fn read_device(
        &self,
        engine: &NativeVectorEngine,
        read: &Q31FirstPickRead,
    ) -> Result<Q31ReadOutput> {
        self.validate_read(read)?;
        engine
            .first_pick_read(
                read,
                &self.stream,
                &self.ids,
                &self.table,
                self.windows.len(),
                self.time,
            )
            .map_err(device_error)
    }

    pub fn train_device(
        &self,
        engine: &NativeVectorEngine,
        read: &Q31FirstPickRead,
        labels: &[Target],
        margin: u64,
        shift: u32,
    ) -> Result<Q31ReadTrainStep> {
        self.validate_read(read)?;
        engine
            .read_train_pick_step(
                read,
                &self.stream,
                &self.ids,
                &self.table,
                self.windows.len(),
                self.time,
                &self.targets(labels)?,
                margin,
                shift,
            )
            .map_err(device_error)
    }

    /// Run the specified-rival operator on the same marshaled tape as stock.
    pub fn train_device_with_rivals(
        &self,
        engine: &NativeVectorEngine,
        read: &Q31FirstPickRead,
        labels: &[Target],
        margin: u64,
        shift: u32,
        rivals: &[u32],
    ) -> Result<Q31ReadTrainStep> {
        self.validate_read(read)?;
        engine
            .read_train_pick_step_with_rivals(
                read,
                &self.stream,
                &self.ids,
                &self.table,
                self.windows.len(),
                self.time,
                &self.targets(labels)?,
                margin,
                shift,
                rivals,
            )
            .map_err(device_error)
    }
}
