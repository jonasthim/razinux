use super::{
    ControlDevice, DiagnosticError, DiagnosticSession, HidHandle, UsbParentObservation,
    pinned_exchange, validate_parent,
};
use razinux_protocol::naga_pro::{
    wired_edit::{ApplyError, ExchangeError},
    wired_effect_edit::{WiredEffectSnapshot, WiredWheelEffectTrial},
};

impl DiagnosticSession {
    pub fn read_wired_wheel_light_trial(
        &mut self,
        parent: &UsbParentObservation,
    ) -> Result<WiredEffectSnapshot, ExchangeError<DiagnosticError>> {
        self.admit_pinned_wired_naga(parent)
            .map_err(ExchangeError::Transport)?;
        let result = WiredWheelEffectTrial::read(&mut self.encoder, |request| {
            exchange(&self.control, &mut self.device, parent, request)
        });
        self.usable = result.is_ok();
        result
    }

    pub fn apply_wired_wheel_light_trial(
        &mut self,
        parent: &UsbParentObservation,
        trial: &WiredWheelEffectTrial,
    ) -> Result<WiredEffectSnapshot, ApplyError<DiagnosticError>> {
        self.admit_pinned_wired_naga(parent)
            .map_err(|error| ApplyError::BeforeWrite(ExchangeError::Transport(error)))?;
        let result = trial.apply_with_transport(&mut self.encoder, |request| {
            exchange(&self.control, &mut self.device, parent, request)
        });
        self.usable = result.is_ok();
        result
    }
}

fn exchange(
    control: &ControlDevice,
    device: &mut HidHandle,
    parent: &UsbParentObservation,
    request: &[u8; 90],
) -> Result<Vec<u8>, DiagnosticError> {
    validate_parent(control, parent)?;
    let response = pinned_exchange(control, device, request)?;
    validate_parent(control, parent)?;
    Ok(response.to_vec())
}
