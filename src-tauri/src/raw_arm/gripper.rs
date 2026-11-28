use super::model::ToolKind;
pub(super) use hex_arm::hardware::MountedGripperState as ToolFeedback;
use hex_arm::hardware::{MountedGripperLimits, MountedGripperTarget, Servo, ToolEncoder};
use hex_arm::GripperSpec;
use serde::Deserialize;
use std::time::Duration;

/// GP80 commands use full opening in metres. GR80 commands use its URDF input angle in radians.
#[derive(Deserialize)]
pub(crate) struct GripperProfile {
    pub(super) kind: ToolKind,
    #[serde(flatten)]
    limits: MountedGripperLimits,
}

impl GripperProfile {
    /// Check the whole tool command before allowing the arm trajectory to start.
    pub(super) fn park(
        self,
        measured: &ToolFeedback,
        spec: GripperSpec<'_>,
        encoder: ToolEncoder,
    ) -> anyhow::Result<GripperMotion> {
        measured.command_mode()?;
        let target = MountedGripperTarget::Position(0.);
        spec.validate_command(target, self.limits, encoder)?;
        Ok(GripperMotion {
            profile: self,
            target,
        })
    }
}

#[derive(Deserialize)]
pub(crate) struct GripperMotion {
    #[serde(flatten)]
    profile: GripperProfile,
    target: MountedGripperTarget,
}

impl GripperMotion {
    pub(super) async fn execute(
        self,
        servo: &mut Servo<'_>,
        period: Duration,
    ) -> hex_arm::Result<()> {
        servo
            .command_mounted_gripper(self.profile.kind, self.target, self.profile.limits, period)
            .await?;
        Ok(())
    }
}
