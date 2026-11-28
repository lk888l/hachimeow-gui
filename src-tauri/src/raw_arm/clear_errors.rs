use can_transport::CanBus;
use hex_arm::hardware::{ArmBus, BusConfig};
use std::sync::Arc;

pub(super) async fn clear_errors(
    bus: Arc<dyn CanBus>,
    config: &BusConfig,
) -> hex_arm::Result<Vec<u8>> {
    ArmBus::new(bus, config.clone())?.clear_faults().await
}
