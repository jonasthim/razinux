use super::*;
fn button(ui: &mut Ui, id: Id, text: &str, kind: w::ButtonKind, enabled: bool) -> egui::Response {
    let rect = Rect::from_min_size(
        ui.cursor().min,
        Vec2::new(w::button_width(ui, text), theme::CONTROL_HEIGHT),
    );
    let response = w::button(ui, id, rect, text, kind, enabled);
    ui.allocate_rect(rect, egui::Sense::hover());
    response
}
pub(super) fn show(ui: &mut Ui, data: &Data<'_>, state: &mut PageState, actions: &mut Vec<Action>) {
    let Some(mut dialog) = state.dialog.take() else {
        return;
    };
    let discard = matches!(dialog, Dialog::Discard);
    let enabled = data.interactive && !state.writing;
    let frame = egui::Frame::new()
        .fill(theme::MODAL)
        .stroke(egui::Stroke::new(m::HAIRLINE, theme::LINE_STRONG))
        .corner_radius(m::DIALOG_RADIUS)
        .inner_margin(m::DIALOG_PADDING)
        .shadow(theme::dialog_shadow());
    let modal=egui::Modal::new(Id::unique("capture-dialog")).backdrop_color(theme::scrim()).frame(frame).show(ui.ctx(),|ui|{
  ui.set_width(m::DIALOG_FORM_WIDTH-m::DIALOG_PADDING*2.);ui.spacing_mut().item_spacing=Vec2::splat(m::CARD_GAP);
  ui.label(egui::RichText::new(if discard{"Discard this capture?"}else{"Export capture"}).font(FontRole::DialogTitle.id()));
  if let Dialog::Export{path,replace}=&mut dialog{
   ui.label(egui::RichText::new("Capture file").font(FontRole::Hint.id()).color(theme::MUTED));
   let response=ui.add_enabled(enabled&&!state.picking,egui::TextEdit::singleline(path).id(Id::unique("capture-export-path")).desired_width(ui.available_width()).font(FontRole::Body.id()).char_limit(p::PATH_LIMIT));
   if response.changed(){*replace=false;state.error=None;}
   if button(ui,Id::unique("capture-choose-file"),if state.picking{"Choosing file…"}else{"Choose file"},w::ButtonKind::Normal,enabled&&!state.picking).clicked(){actions.push(Action::ChooseFile);}
   ui.add_enabled_ui(enabled&&!state.picking,|ui|{w::toggle(ui,Id::unique("capture-export-replace"),"Replace existing file",replace);});
   ui.label(egui::RichText::new(if data.control.origin()==Some(CaptureOrigin::Demonstration){"This file is labelled as demonstration data. Nothing is uploaded."}else{"The capture is saved locally. Nothing is uploaded."}).font(FontRole::Hint.id()).color(theme::MUTED));
  }else{ui.label(egui::RichText::new("The collected reports and marks will be discarded. An existing exported file is kept.").font(FontRole::Body.id()));}
  if let Some(error)=&state.error{egui::ScrollArea::vertical().id_salt("capture-export-error").max_height(p::ERROR_HEIGHT).show(ui,|ui|{ui.label(egui::RichText::new(error).font(FontRole::Hint.id()).color(theme::DANGER));});}
  ui.horizontal(|ui|{
   let cancel=button(ui,Id::unique("capture-dialog-cancel"),"Cancel",w::ButtonKind::Ghost,enabled);
   if state.focus_cancel&&enabled{cancel.request_focus();}
   if cancel.clicked(){actions.push(Action::CloseDialog);}
   let can_write=matches!(&dialog,Dialog::Export{path,..} if !path.trim().is_empty())&&!state.picking;
   if button(ui,Id::unique("capture-dialog-confirm"),if state.writing{"Saving…"}else if discard{"Discard capture"}else{"Export capture"},if discard{w::ButtonKind::Danger}else{w::ButtonKind::Primary},enabled&&(discard||can_write)).clicked(){actions.push(if discard{Action::ConfirmDiscard}else{Action::Write});}
  });
 });
    state.focus_cancel = false;
    if enabled && modal.should_close() {
        actions.push(Action::CloseDialog);
    }
    state.dialog = Some(dialog);
}
