
// Normalize the already checked crossed schema to the exact 4418 parity procedure.
pub(super) fn compare_crossed(device: &Value, ordinary: &Value) -> R<usize> {
    let mut device = device.clone();
    device["schema"] = json!("uor-r4.4418-source-writer-cold/1");
    compare(&device, ordinary)
}
