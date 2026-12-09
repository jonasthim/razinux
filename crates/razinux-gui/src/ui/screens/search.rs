//! Keyboard/pointer palette. Results carry stable typed commands.
use super::common::scope;
use crate::{
    search::{Command, Entry, Group, PageState, matching},
    ui::{
        icons::Icon,
        theme::{self, FontRole, metrics as m, search as p},
        widgets as w,
    },
};
use eframe::egui::{self, Id, Pos2, Rect, Stroke, Ui, Vec2};
#[derive(Default)]
pub struct Output {
    pub close: bool,
    pub command: Option<Command>,
}
enum Item<'a> {
    Header(Group),
    Result(&'a Entry),
}
struct Row<'a> {
    top: f32,
    height: f32,
    item: Item<'a>,
}
fn keycap(ui: &Ui, id: Id, pos: Pos2, text: &str) -> f32 {
    let width = w::galley(ui, text, FontRole::Caps, theme::MUTED).size().x + p::KEY_PAD * 2.;
    let rect = Rect::from_min_size(pos, Vec2::new(width, p::KEY_HEIGHT));
    ui.painter().rect_stroke(
        rect,
        p::KEY_RADIUS,
        Stroke::new(m::HAIRLINE, theme::LINE_STRONG),
        egui::StrokeKind::Inside,
    );
    w::label_center(ui, id, rect.center(), text, FontRole::Caps, theme::MUTED);
    width
}
pub fn show(ui: &mut Ui, query: &mut String, state: &mut PageState, entries: &[Entry]) -> Output {
    let mut output = Output::default();
    let id = Id::unique("search-palette");
    let field = Id::unique("search-query");
    let opening = state.focus;
    let (delta, enter, escape, pointer_moved, text_input) = ui.input_mut(|input| {
        let delta = input.count_and_consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown)
            as isize
            - input.count_and_consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp) as isize;
        (
            delta,
            input.consume_key(egui::Modifiers::NONE, egui::Key::Enter),
            input.consume_key(egui::Modifiers::NONE, egui::Key::Escape),
            input
                .events
                .iter()
                .any(|e| matches!(e, egui::Event::PointerMoved(_))),
            input
                .events
                .iter()
                .any(|e| matches!(e, egui::Event::Text(_) | egui::Event::Paste(_))),
        )
    });
    // Egui queues directional focus before events are consumed. The palette owns
    // these arrows, so cancel that queued move as well as consuming the key.
    if delta != 0 {
        ui.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
    }
    if opening || delta != 0 || text_input {
        ui.ctx().memory_mut(|m| m.request_focus(field));
    }
    let focused = ui.ctx().memory(|m| m.focused());
    let frame = egui::Frame::new()
        .fill(theme::MODAL)
        .stroke(Stroke::new(m::HAIRLINE, theme::LINE_STRONG))
        .corner_radius(m::DIALOG_RADIUS)
        .inner_margin(theme::shell::ZERO)
        .shadow(theme::dialog_shadow());
    let area =
        egui::Modal::default_area(id).anchor(egui::Align2::CENTER_TOP, Vec2::new(p::ZERO, p::TOP));
    let response=egui::Modal::new(id).area(area).backdrop_color(theme::scrim()).frame(frame).show(ui.ctx(),|ui|{
  ui.set_width(m::SEARCH_WIDTH-m::HAIRLINE*2.);ui.spacing_mut().item_spacing=Vec2::ZERO;
  let (query_row,_)=ui.allocate_exact_size(Vec2::new(ui.available_width(),p::QUERY_HEIGHT),egui::Sense::hover());
  Icon::Search.paint(ui,Rect::from_center_size(Pos2::new(query_row.left()+p::HEADER_PAD+p::ICON/2.,query_row.center().y),Vec2::splat(p::ICON)),theme::MUTED);
  let esc_width=w::galley(ui,"Esc",FontRole::Caps,theme::MUTED).size().x+p::KEY_PAD*2.;keycap(ui,id.with("esc"),Pos2::new(query_row.right()-p::HEADER_PAD-esc_width,query_row.center().y-p::KEY_HEIGHT/2.),"Esc");
  let input_rect=Rect::from_min_max(Pos2::new(query_row.left()+p::INPUT_X,query_row.center().y-theme::CONTROL_HEIGHT/2.),Pos2::new(query_row.right()-p::HEADER_PAD-esc_width-p::HEADER_GAP,query_row.center().y+theme::CONTROL_HEIGHT/2.));
  let changed=scope(ui,input_rect,id.with("field-area"),|ui|{ui.add_sized(input_rect.size(),egui::TextEdit::singleline(query).id(field).font(FontRole::SearchQuery.id()).frame(egui::Frame::NONE).margin(Vec2::ZERO).hint_text("Search devices, settings and actions").char_limit(p::QUERY_LIMIT)).changed()});
  ui.advance_cursor_after_rect(query_row);
  ui.ctx().accesskit_node_builder(field, |n| n.set_label("Search devices, settings and actions"));
  if changed{state.selection.command=None;state.scroll_y=0.;state.error=None;}
  ui.painter().line_segment([query_row.left_bottom(),query_row.right_bottom()],Stroke::new(m::HAIRLINE,theme::LINE_STRONG));
  let results=matching(entries,query);state.selection.reconcile(&results);
  if !opening&&let Some(command)=results.iter().find(|e|focused==Some(Id::unique(("search-result",e.command)))&&e.available).map(|e|e.command){state.selection.command=Some(command);}
  if delta!=0{state.selection.step(&results,delta);state.error=None;}
  if enter&&!opening&&!escape{output.command=state.selection.command;}
  let mut rows=vec![];let mut total=p::ZERO;
  for group in [Group::GoTo,Group::Actions]{let group_entries=results.iter().copied().filter(|e|e.group==group).collect::<Vec<_>>();if group_entries.is_empty(){continue;}let height=if rows.is_empty(){p::FIRST_HEADER}else{p::GROUP_HEADER};rows.push(Row{top:total,height,item:Item::Header(group)});total+=height;for entry in group_entries{rows.push(Row{top:total,height:p::ROW_HEIGHT,item:Item::Result(entry)});total+=p::ROW_HEIGHT;}}
  let max_height=(p::MAX_RESULTS_HEIGHT-if state.error.is_some(){p::ERROR_HEIGHT}else{p::ZERO}).min(total.max(p::EMPTY_HEIGHT));
  if (delta!=0||changed||opening)&&let Some(row)=rows.iter().find(|r|matches!(&r.item,Item::Result(e) if Some(e.command)==state.selection.command)){
   if row.top<state.scroll_y{state.scroll_y=row.top;}else if row.top+row.height>state.scroll_y+max_height{state.scroll_y=(row.top+row.height-max_height).max(p::ZERO);}
  }
  egui::Frame::new().inner_margin(p::BODY_PAD).show(ui,|ui|{
   if rows.is_empty(){let (rect,_)=ui.allocate_exact_size(Vec2::new(ui.available_width(),p::EMPTY_HEIGHT),egui::Sense::hover());w::label_at(ui,id.with("empty"),rect.min+Vec2::splat(p::ROW_PAD),"No results found",FontRole::Body,theme::MUTED);}
   else{let scroll=egui::ScrollArea::vertical().id_salt(id.with("results-scroll")).max_height(max_height).vertical_scroll_offset(state.scroll_y).auto_shrink([false,true]).show_viewport(ui,|ui,viewport|{
    ui.set_height(total);let start=rows.partition_point(|r|r.top+r.height<viewport.min.y);let end=rows.partition_point(|r|r.top<=viewport.max.y);let origin=ui.max_rect().min;let width=ui.available_width();
    for row in &rows[start..end]{let rect=Rect::from_min_size(origin+Vec2::new(p::ZERO,row.top),Vec2::new(width,row.height));scope(ui,rect,id.with(("visible-row",row.top.to_bits())),|ui|{
     match &row.item{
      Item::Header(group)=>{w::label_at(ui,id.with(if *group==Group::GoTo{"go-to"}else{"actions"}),rect.min+Vec2::new(p::ROW_PAD,p::HEADER_TEXT_Y),if *group==Group::GoTo{"GO TO"}else{"ACTIONS"},FontRole::Caps,theme::FAINT);},
      Item::Result(entry)=>{
       let button=Rect::from_min_max(rect.min,rect.max-Vec2::new(p::ZERO,p::ROW_GAP));let result_id=Id::unique(("search-result",entry.command));let r=w::interaction(ui,result_id,button,&entry.label,entry.available);
       if r.hovered()&&pointer_moved&&delta==0&&entry.available{state.selection.command=Some(entry.command);}
       let selected=Some(entry.command)==state.selection.command;
       if selected||r.hovered(){ui.painter().rect_filled(button,theme::RADIUS_CONTROL,if selected{theme::RAISED}else{theme::PANEL});}
       ui.ctx().accesskit_node_builder(result_id,|n|n.set_selected(selected));
       let detail=entry.reason.as_deref().unwrap_or(&entry.detail);let detail_width=w::galley(ui,detail,FontRole::Hint,theme::MUTED).size().x.min(p::DETAIL_MAX);
       w::elided_label(ui,result_id.with("detail"),Rect::from_min_max(Pos2::new(button.right()-p::ROW_PAD-detail_width,button.top()),Pos2::new(button.right()-p::ROW_PAD,button.bottom())),detail,FontRole::Hint,theme::MUTED);
       w::elided_label(ui,result_id.with("label"),Rect::from_min_max(button.min+Vec2::new(p::ROW_PAD,p::ZERO),Pos2::new(button.right()-p::ROW_PAD-detail_width-p::DETAIL_GAP,button.bottom())),&entry.label,FontRole::SearchResult,if entry.available{theme::TEXT}else{theme::FAINT});
       w::describe(ui,&r,detail);if r.clicked()&&entry.available{output.command=Some(entry.command);}
      }
     }
    });}
   });state.scroll_y=scroll.state.clamped_offset().y;}
  });
  if let Some(error)=&state.error{egui::Frame::new().inner_margin(p::BODY_PAD).show(ui,|ui|{egui::ScrollArea::vertical().id_salt(id.with("error-scroll")).max_height(p::ERROR_HEIGHT).show(ui,|ui|{ui.label(egui::RichText::new(error).font(FontRole::Hint.id()).color(theme::DANGER));});});}
  let (footer,_)=ui.allocate_exact_size(Vec2::new(ui.available_width(),p::FOOTER_HEIGHT),egui::Sense::hover());ui.painter().line_segment([footer.left_top(),footer.right_top()],Stroke::new(m::HAIRLINE,theme::LINE_STRONG));let y=footer.center().y-p::KEY_HEIGHT/2.;let mut x=footer.left()+p::HEADER_PAD;
  for (index,text) in ["Up","Down"].into_iter().enumerate(){x+=keycap(ui,id.with(("move-key",index)),Pos2::new(x,y),text)+p::FOOTER_GAP;}
  w::label_at(ui,id.with("move"),Pos2::new(x,footer.center().y-FontRole::Hint.size()/2.),"Move",FontRole::Hint,theme::MUTED);x+=w::galley(ui,"Move",FontRole::Hint,theme::MUTED).size().x+p::FOOTER_SECTION_GAP;
  x+=keycap(ui,id.with("enter"),Pos2::new(x,y),"Enter")+p::FOOTER_GAP;w::label_at(ui,id.with("open"),Pos2::new(x,footer.center().y-FontRole::Hint.size()/2.),"Open",FontRole::Hint,theme::MUTED);
 });
    state.focus = false;
    output.close = escape || response.should_close();
    if output.close {
        output.command = None;
    }
    output
}
