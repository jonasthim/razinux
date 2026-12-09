//! Validated device edits and preview dispatch. No transport is owned here.
use super::*;
impl DesktopApp {
    pub fn keyboard_edit(
        &mut self,
        id: DeviceId,
        edit: crate::ui::screens::keyboard_edit::KeyboardEdit,
    ) -> Result<bool, BackendError> {
        if self.workspace_busy() {
            return Err(BackendError::Busy);
        }
        let device = self
            .backend
            .devices()
            .into_iter()
            .find(|d| d.id == id)
            .ok_or(BackendError::NotFound)?;
        let draft = self.drafts.get_mut(&id).ok_or(BackendError::NotFound)?;
        crate::ui::screens::keyboard_edit::edit_keyboard(&device, &mut draft.edited, edit)
            .map_err(BackendError::Invalid)
    }
    pub fn layer_edit(
        &mut self,
        id: DeviceId,
        edit: crate::ui::screens::keyboard_edit::LayerEdit,
    ) -> Result<bool, BackendError> {
        if self.route != Route::Device(id, DeviceSection::Lighting) {
            return Err(BackendError::NotFound);
        }
        if self.workspace_busy() {
            return Err(BackendError::Busy);
        }
        let device = self
            .backend
            .devices()
            .into_iter()
            .find(|d| d.id == id)
            .ok_or(BackendError::NotFound)?;
        let draft = self.drafts.get_mut(&id).ok_or(BackendError::NotFound)?;
        let changed =
            crate::ui::screens::keyboard_edit::edit_layer(&device, &mut draft.edited, edit)
                .map_err(BackendError::Invalid)?;
        if changed && device.connected {
            self.preview_lighting(id)?;
        }
        Ok(changed)
    }
    pub fn mouse_edit(
        &mut self,
        id: DeviceId,
        edit: crate::ui::screens::mouse_edit::MouseEdit,
    ) -> Result<bool, BackendError> {
        if self.workspace_busy() {
            return Err(BackendError::Busy);
        }
        let device = self
            .backend
            .devices()
            .into_iter()
            .find(|d| d.id == id)
            .ok_or(BackendError::NotFound)?;
        let draft = self.drafts.get_mut(&id).ok_or(BackendError::NotFound)?;
        crate::ui::screens::mouse_edit::edit_mouse(&device, &mut draft.edited, edit)
            .map_err(BackendError::Invalid)
    }
    pub fn lighting_edit(
        &mut self,
        id: DeviceId,
        targets: &[String],
        edit: crate::ui::screens::mouse_edit::LightingEdit,
    ) -> Result<bool, BackendError> {
        if self.route != Route::Device(id, DeviceSection::Lighting) {
            return Err(BackendError::NotFound);
        }
        if self.workspace_busy() {
            return Err(BackendError::Busy);
        }
        let device = self
            .backend
            .devices()
            .into_iter()
            .find(|d| d.id == id)
            .ok_or(BackendError::NotFound)?;
        let draft = self.drafts.get_mut(&id).ok_or(BackendError::NotFound)?;
        let changed = crate::ui::screens::mouse_edit::edit_lighting(
            &device,
            &mut draft.edited,
            targets,
            edit,
        )
        .map_err(BackendError::Invalid)?;
        if changed && device.connected {
            self.preview_lighting(id)?;
        }
        Ok(changed)
    }
    pub fn preview_lighting(&mut self, id: DeviceId) -> Result<(), BackendError> {
        if self.workspace_busy() {
            return Err(BackendError::Busy);
        }
        if self.route != Route::Device(id, DeviceSection::Lighting) {
            return Err(BackendError::PreviewUnavailable);
        }
        let draft = self.drafts.get_mut(&id).ok_or(BackendError::NotFound)?;
        let result = draft.preview(id, self.backend.as_mut());
        if let Err(error) = &result {
            self.preview_failure(id, RetryKind::Preview, error)
        }
        result
    }
    pub(super) fn preview_failure(&mut self, id: DeviceId, kind: RetryKind, error: &BackendError) {
        let retry = self.retry_context(id, kind);
        let notice = self.notices.push(
            NoticeKind::Failure,
            if kind == RetryKind::StopPreview {
                "Could not restore lighting"
            } else {
                "Could not preview lighting"
            }
            .into(),
            error.to_string(),
            self.started.elapsed().as_millis() as u64,
        );
        if let Some(n) = self.notices.items.iter_mut().find(|n| n.id == notice) {
            n.retry = retry
        }
    }
}
