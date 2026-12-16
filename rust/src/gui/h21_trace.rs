use super::h21_log::{Ids, hex, units};
use super::h21_popup::{FbRow, Host, Slot};
use super::set::W;
use crate::types::{Vector2f, Vector3f};
use std::fmt::Write;

macro_rules! ops {
    ($($n:ident),* $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        #[repr(i32)]
        pub enum Op { $($n),* }
        pub const OP_NAMES: &[&str] = &[$(stringify!($n)),*];
        impl Op {
            pub fn from_i32(v: i32) -> Option<Op> {
                $(if v == Op::$n as i32 { return Some(Op::$n); })*
                None
            }
        }
    };
}

ops!(
    VirtualSize,
    PopupZ,
    IncPopupZ,
    PopupCount,
    GetAttention,
    GetFocused,
    GetDefaultFocus,
    SetAttention,
    SetFocused,
    SetDefaultFocus,
    PushAttention,
    PushFocused,
    PushDefaultFocus,
    PopAttention,
    PopFocused,
    PopDefaultFocus,
    DestroyWidget,
    CreateWindow,
    CreateButton,
    CreateLabel,
    CreateSlider,
    CreateTextbox,
    CreateFrame,
    CreateCombo,
    CreateList,
    MessageBox,
    DestroyPopup,
    AddResourceDir,
    RunCallback,
    CallDestroyCb,
    AddCallback,
    SetText,
    GetText,
    SetPosition,
    SetSize,
    SetGlobalPosition,
    GetGlobalPosition,
    GetSize,
    SetEnabled,
    SetVisible,
    SetFocusNav,
    SetGlobalUiListener,
    WinCloseDisables,
    WinEscCloses,
    WinGetEsc,
    WinStatic,
    WinDrawLabel,
    WinFontSize,
    InsideBounds,
    BtnUpImage,
    SliderGet,
    SliderSet,
    TbGetNum,
    TbSetNum,
    TbLower,
    TbUpper,
    TbDecimals,
    TbForceEnter,
    TbLostFocus,
    TbSelectAll,
    TbKbOpen,
    TbKbClose,
    TbUserData,
    TbKeySkip,
    TbKey,
    FrameColor,
    FrameDrawBg,
    FrameBgZ,
    CbCanEdit,
    CbItemNum,
    CbSelected,
    CbItemText,
    CbAddItem,
    CbClear,
    CbSetSelected,
    MlAddColumn,
    MlColWidth,
    MlSelected,
    MlProp1,
    MlClear,
    MlAddRow,
    FbNavUp,
    FbNavTo,
    FbFullPath,
    FbPathCount,
    FbPathPop,
    FbPathClear,
    FbPathEntry,
    FbDirs,
    FbCatCount,
    FbCatName,
    FbCatFilterCount,
    FbCatFilter,
    FbInit,
    FbRootCount,
    FbRoot,
    FbList,
    FbRow,
    FpLoadGfx,
    FileExists,
    FolderExists,
    SaveDest,
    LoadDest,
    TextLen,
    FontSize,
    ColorRead,
    ColorWrite,
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Cmd {
    pub op: i32,
    pub i: [i32; 3],
    pub w: [W; 2],
    pub f: [f32; 6],
    pub p: [usize; 2],
    pub s: [*const u32; 4],
    pub n: [usize; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ret {
    pub w: W,
    pub i: i32,
    pub f: [f32; 4],
    pub s: [*const u32; 3],
    pub n: [usize; 3],
}

impl Default for Ret {
    fn default() -> Self {
        Ret {
            w: 0,
            i: 0,
            f: [0.0; 4],
            s: [std::ptr::null(); 3],
            n: [0; 3],
        }
    }
}

impl Cmd {
    pub fn new(op: Op) -> Cmd {
        Cmd {
            op: op as i32,
            i: [0; 3],
            w: [0; 2],
            f: [0.0; 6],
            p: [0; 2],
            s: [std::ptr::null(); 4],
            n: [0; 4],
        }
    }

    fn w(mut self, a: W) -> Cmd {
        self.w[0] = a;
        self
    }

    fn w2(mut self, a: W) -> Cmd {
        self.w[1] = a;
        self
    }

    fn i(mut self, k: usize, v: i32) -> Cmd {
        if let Some(d) = self.i.get_mut(k) {
            *d = v;
        }
        self
    }

    fn f(mut self, k: usize, v: f32) -> Cmd {
        if let Some(d) = self.f.get_mut(k) {
            *d = v;
        }
        self
    }

    fn v3(mut self, v: Vector3f) -> Cmd {
        self.f[0] = v.x;
        self.f[1] = v.y;
        self.f[2] = v.z;
        self
    }

    fn v2at(mut self, k: usize, v: Vector2f) -> Cmd {
        if let Some([a, b]) = self.f.get_mut(k..k + 2) {
            *a = v.x;
            *b = v.y;
        }
        self
    }

    fn p(mut self, k: usize, v: usize) -> Cmd {
        if let Some(d) = self.p.get_mut(k) {
            *d = v;
        }
        self
    }

    fn s(mut self, k: usize, v: &[u32]) -> Cmd {
        if let (Some(p), Some(n)) = (self.s.get_mut(k), self.n.get_mut(k)) {
            *p = v.as_ptr();
            *n = v.len();
        }
        self
    }
}

fn copy_str(r: &Ret, k: usize) -> Vec<u32> {
    match (r.s.get(k), r.n.get(k)) {
        (Some(&p), Some(&n)) if !p.is_null() => {
            unsafe { std::slice::from_raw_parts(p, n) }.to_vec()
        }
        _ => Vec::new(),
    }
}

fn create(o: Op, pos: Vector3f, size: Vector2f, parent: W) -> Cmd {
    Cmd::new(o).v3(pos).v2at(3, size).w(parent)
}

pub fn fmt_cmd(c: &Cmd, ids: &mut Ids) -> String {
    let mut o = format!(
        "> {}",
        OP_NAMES
            .get(usize::try_from(c.op).unwrap_or(usize::MAX))
            .copied()
            .unwrap_or("?")
    );
    for (k, v) in c.i.iter().enumerate().filter(|(_, v)| **v != 0) {
        let _ = write!(o, " i{k}={v}");
    }
    for (k, v) in c.w.iter().enumerate().filter(|(_, v)| **v != 0) {
        let _ = write!(o, " w{k}={}", ids.id(*v));
    }
    for (k, v) in c.f.iter().enumerate().filter(|(_, v)| v.to_bits() != 0) {
        let _ = write!(o, " f{k}={:08x}", v.to_bits());
    }
    for (k, v) in c.p.iter().enumerate().filter(|(_, v)| **v != 0) {
        let _ = write!(o, " p{k}={}", ids.id(*v));
    }
    for (k, (p, n)) in
        c.s.iter()
            .zip(&c.n)
            .enumerate()
            .filter(|(_, (p, _))| !p.is_null())
    {
        let _ = write!(o, " s{k}={}", hex(unsafe { units(*p, *n) }));
    }
    o
}

pub fn fmt_ret(r: &Ret, ids: &mut Ids) -> String {
    let mut o = format!("< w={} i={} f=", ids.id(r.w), r.i);
    for (k, v) in r.f.iter().enumerate() {
        let _ = write!(o, "{}{:x}", if k == 0 { "" } else { "," }, v.to_bits());
    }
    o.push_str(" s=");
    for (k, (p, n)) in r.s.iter().zip(&r.n).enumerate() {
        if k != 0 {
            o.push(';');
        }
        if p.is_null() {
            o.push('-');
        } else {
            o.push_str(&hex(unsafe { units(*p, *n) }));
        }
    }
    o
}

fn idx(i: usize) -> i32 {
    i32::try_from(i).unwrap_or(0)
}

fn len(r: &Ret) -> usize {
    usize::try_from(r.i).unwrap_or(0)
}

const GET: [Op; 3] = [Op::GetAttention, Op::GetFocused, Op::GetDefaultFocus];
const SET: [Op; 3] = [Op::SetAttention, Op::SetFocused, Op::SetDefaultFocus];
const PUSH: [Op; 3] = [Op::PushAttention, Op::PushFocused, Op::PushDefaultFocus];
const POP: [Op; 3] = [Op::PopAttention, Op::PopFocused, Op::PopDefaultFocus];

fn pick(t: [Op; 3], s: Slot) -> Op {
    t[s as usize]
}

pub trait Exec {
    fn exec(&self, c: &Cmd) -> Ret;

    fn run(&self, c: Cmd) -> Ret {
        self.exec(&c)
    }
}

impl<T: Exec> Host for T {
    fn virtual_size(&self) -> [f32; 2] {
        let f = self.run(Cmd::new(Op::VirtualSize)).f;
        [f[0], f[1]]
    }

    fn popup_z(&self) -> f32 {
        self.run(Cmd::new(Op::PopupZ)).f[0]
    }

    fn inc_popup_z(&self) {
        self.run(Cmd::new(Op::IncPopupZ));
    }

    fn add_popup_count(&self, delta: i32) {
        self.run(Cmd::new(Op::PopupCount).i(0, delta));
    }

    fn slot(&self, s: Slot) -> W {
        self.run(Cmd::new(pick(GET, s))).w
    }

    fn set_slot(&self, s: Slot, w: W) {
        self.run(Cmd::new(pick(SET, s)).w(w));
    }

    fn push_slot(&self, s: Slot) {
        self.run(Cmd::new(pick(PUSH, s)));
    }

    fn pop_slot(&self, s: Slot) {
        self.run(Cmd::new(pick(POP, s)));
    }

    fn destroy_widget(&self, w: W, immediate: bool) {
        self.run(Cmd::new(Op::DestroyWidget).w(w).i(0, i32::from(immediate)));
    }

    fn create_window(&self, close: bool, pos: Vector3f, size: Vector2f) -> W {
        self.run(
            Cmd::new(Op::CreateWindow)
                .i(0, i32::from(close))
                .v3(pos)
                .v2at(3, size),
        )
        .w
    }

    fn create_button(&self, pos: Vector3f, size: Vector2f, text: &[u32], parent: W) -> W {
        self.run(create(Op::CreateButton, pos, size, parent).s(0, text))
            .w
    }

    fn create_label(&self, pos: Vector3f, size: Vector2f, text: &[u32], parent: W) -> W {
        self.run(create(Op::CreateLabel, pos, size, parent).s(0, text))
            .w
    }

    fn create_slider(&self, pos: Vector3f, size: Vector2f, parent: W, max: i32) -> W {
        self.run(create(Op::CreateSlider, pos, size, parent).i(1, max))
            .w
    }

    fn create_textbox(
        &self,
        pos: Vector3f,
        size: Vector2f,
        parent: W,
        text: &[u32],
        numeric: i32,
        step: f32,
    ) -> W {
        self.run(
            create(Op::CreateTextbox, pos, size, parent)
                .s(0, text)
                .i(0, numeric)
                .f(5, step),
        )
        .w
    }

    fn create_frame(&self, pos: Vector3f, size: Vector2f, parent: W, bg: bool) -> W {
        self.run(create(Op::CreateFrame, pos, size, parent).i(0, i32::from(bg)))
            .w
    }

    fn create_combo(&self, pos: Vector3f, size: Vector2f, parent: W) -> W {
        self.run(create(Op::CreateCombo, pos, size, parent).s(0, &[]))
            .w
    }

    fn create_list(&self, pos: Vector3f, size: Vector2f, parent: W) -> W {
        self.run(create(Op::CreateList, pos, size, parent)).w
    }

    fn message_box(&self, label: &[u32], text: &[u32], b1: &[u32], b2: &[u32], tag: i32) {
        self.run(
            Cmd::new(Op::MessageBox)
                .s(0, label)
                .s(1, text)
                .s(2, b1)
                .s(3, b2)
                .i(0, tag),
        );
    }

    fn destroy_popup(&self) {
        self.run(Cmd::new(Op::DestroyPopup));
    }

    fn add_resource_dir(&self, path: &[u32]) {
        self.run(Cmd::new(Op::AddResourceDir).s(0, path));
    }

    fn run_callback(&self, cb: [usize; 2], w: W, mode: i32, val: i32) -> bool {
        self.run(
            Cmd::new(Op::RunCallback)
                .p(0, cb[0])
                .p(1, cb[1])
                .w(w)
                .i(0, mode)
                .i(1, val),
        )
        .i != 0
    }

    fn call_destroy_callback(&self, cb: [usize; 2]) {
        self.run(Cmd::new(Op::CallDestroyCb).p(0, cb[0]).p(1, cb[1]));
    }

    fn add_callback(&self, w: W, msg: i32, tag: i32) {
        self.run(Cmd::new(Op::AddCallback).w(w).i(0, msg).i(1, tag));
    }

    fn set_text(&self, w: W, text: &[u32]) {
        self.run(Cmd::new(Op::SetText).w(w).s(0, text));
    }

    fn text(&self, w: W) -> Vec<u32> {
        copy_str(&self.run(Cmd::new(Op::GetText).w(w)), 0)
    }

    fn set_position(&self, w: W, pos: Vector3f) {
        self.run(Cmd::new(Op::SetPosition).w(w).v3(pos));
    }

    fn set_size(&self, w: W, size: Vector2f) {
        self.run(Cmd::new(Op::SetSize).w(w).v2at(0, size));
    }

    fn set_global_position(&self, w: W, pos: Vector3f) {
        self.run(Cmd::new(Op::SetGlobalPosition).w(w).v3(pos));
    }

    fn global_position(&self, w: W) -> [f32; 3] {
        let f = self.run(Cmd::new(Op::GetGlobalPosition).w(w)).f;
        [f[0], f[1], f[2]]
    }

    fn size(&self, w: W) -> [f32; 2] {
        let f = self.run(Cmd::new(Op::GetSize).w(w)).f;
        [f[0], f[1]]
    }

    fn set_enabled(&self, w: W, on: bool) {
        self.run(Cmd::new(Op::SetEnabled).w(w).i(0, i32::from(on)));
    }

    fn set_visible(&self, w: W, on: bool) {
        self.run(Cmd::new(Op::SetVisible).w(w).i(0, i32::from(on)));
    }

    fn set_focus_nav(&self, w: W, dir: i32, to: W) {
        self.run(Cmd::new(Op::SetFocusNav).w(w).i(0, dir).w2(to));
    }

    fn set_global_ui_listener(&self, w: W, on: bool) {
        self.run(Cmd::new(Op::SetGlobalUiListener).w(w).i(0, i32::from(on)));
    }

    fn window_set_close_disables(&self, w: W, on: bool) {
        self.run(Cmd::new(Op::WinCloseDisables).w(w).i(0, i32::from(on)));
    }

    fn window_set_escape_closes(&self, w: W, on: bool) {
        self.run(Cmd::new(Op::WinEscCloses).w(w).i(0, i32::from(on)));
    }

    fn window_escape_closes(&self, w: W) -> bool {
        self.run(Cmd::new(Op::WinGetEsc).w(w)).i != 0
    }

    fn window_set_static(&self, w: W, on: bool) {
        self.run(Cmd::new(Op::WinStatic).w(w).i(0, i32::from(on)));
    }

    fn window_set_draw_label(&self, w: W, on: bool) {
        self.run(Cmd::new(Op::WinDrawLabel).w(w).i(0, i32::from(on)));
    }

    fn window_font_size(&self, w: W) -> [f32; 2] {
        let f = self.run(Cmd::new(Op::WinFontSize).w(w)).f;
        [f[0], f[1]]
    }

    fn inside_bounds(&self, w: W) {
        self.run(Cmd::new(Op::InsideBounds).w(w));
    }

    fn button_up_image(&self, w: W) {
        self.run(Cmd::new(Op::BtnUpImage).w(w));
    }

    fn slider_value(&self, w: W) -> i32 {
        self.run(Cmd::new(Op::SliderGet).w(w)).i
    }

    fn slider_set(&self, w: W, value: i32, notify: bool) {
        self.run(
            Cmd::new(Op::SliderSet)
                .w(w)
                .i(0, value)
                .i(1, i32::from(notify)),
        );
    }

    fn tb_numeric(&self, w: W) -> f32 {
        self.run(Cmd::new(Op::TbGetNum).w(w)).f[0]
    }

    fn tb_set_numeric(&self, w: W, v: f32) {
        self.run(Cmd::new(Op::TbSetNum).w(w).f(0, v));
    }

    fn tb_set_lower(&self, w: W, on: bool, v: f32) {
        self.run(Cmd::new(Op::TbLower).w(w).i(0, i32::from(on)).f(0, v));
    }

    fn tb_set_upper(&self, w: W, on: bool, v: f32) {
        self.run(Cmd::new(Op::TbUpper).w(w).i(0, i32::from(on)).f(0, v));
    }

    fn tb_set_decimals(&self, w: W, n: i32) {
        self.run(Cmd::new(Op::TbDecimals).w(w).i(0, n));
    }

    fn tb_set_force_enter(&self, w: W, on: bool) {
        self.run(Cmd::new(Op::TbForceEnter).w(w).i(0, i32::from(on)));
    }

    fn tb_set_enter_on_lost_focus(&self, w: W, on: bool) {
        self.run(Cmd::new(Op::TbLostFocus).w(w).i(0, i32::from(on)));
    }

    fn tb_select_all(&self, w: W) {
        self.run(Cmd::new(Op::TbSelectAll).w(w));
    }

    fn tb_user_data(&self, w: W) -> W {
        self.run(Cmd::new(Op::TbUserData).w(w)).w
    }

    fn tb_key_skip(&self, w: W, key: i32, unicode: i32) -> bool {
        self.run(Cmd::new(Op::TbKeySkip).w(w).i(0, key).i(1, unicode))
            .i
            != 0
    }

    fn tb_key(&self, w: W, key: i32) -> bool {
        self.run(Cmd::new(Op::TbKey).w(w).i(0, key)).i != 0
    }

    fn tb_kb_open(&self, w: W) {
        self.run(Cmd::new(Op::TbKbOpen).w(w));
    }

    fn tb_kb_close(&self, w: W) {
        self.run(Cmd::new(Op::TbKbClose).w(w));
    }

    fn frame_set_color(&self, w: W, rgb: [f32; 3]) {
        self.run(
            Cmd::new(Op::FrameColor)
                .w(w)
                .f(0, rgb[0])
                .f(1, rgb[1])
                .f(2, rgb[2])
                .f(3, 1.0),
        );
    }

    fn frame_set_draw_bg(&self, w: W, on: bool) {
        self.run(Cmd::new(Op::FrameDrawBg).w(w).i(0, i32::from(on)));
    }

    fn frame_set_bg_z(&self, w: W, z: f32) {
        self.run(Cmd::new(Op::FrameBgZ).w(w).f(0, z));
    }

    fn combo_set_can_edit(&self, w: W, on: bool) {
        self.run(Cmd::new(Op::CbCanEdit).w(w).i(0, i32::from(on)));
    }

    fn combo_len(&self, w: W) -> i32 {
        self.run(Cmd::new(Op::CbItemNum).w(w)).i
    }

    fn combo_selected(&self, w: W) -> i32 {
        self.run(Cmd::new(Op::CbSelected).w(w)).i
    }

    fn combo_item(&self, w: W, i: i32) -> Vec<u32> {
        copy_str(&self.run(Cmd::new(Op::CbItemText).w(w).i(0, i)), 0)
    }

    fn combo_add(&self, w: W, text: &[u32]) {
        self.run(Cmd::new(Op::CbAddItem).w(w).s(0, text));
    }

    fn combo_clear(&self, w: W) {
        self.run(Cmd::new(Op::CbClear).w(w));
    }

    fn combo_select(&self, w: W, i: i32) {
        self.run(Cmd::new(Op::CbSetSelected).w(w).i(0, i));
    }

    fn list_add_column(&self, w: W, i: usize, align: i32, name: &[u32]) {
        self.run(
            Cmd::new(Op::MlAddColumn)
                .w(w)
                .s(0, name)
                .i(0, idx(i))
                .i(1, align),
        );
    }

    fn list_set_column_width(&self, w: W, i: usize, width: f32) {
        self.run(Cmd::new(Op::MlColWidth).w(w).i(0, idx(i)).f(0, width));
    }

    fn list_selected(&self, w: W) -> i32 {
        self.run(Cmd::new(Op::MlSelected).w(w)).i
    }

    fn list_prop1(&self, w: W, i: i32) -> Option<Vec<u32>> {
        let r = self.run(Cmd::new(Op::MlProp1).w(w).i(0, i));
        (r.i == 2).then(|| copy_str(&r, 0))
    }

    fn list_clear(&self, w: W) {
        self.run(Cmd::new(Op::MlClear).w(w));
    }

    fn list_add_root(&self, w: W, name: &[u32]) {
        self.run(Cmd::new(Op::MlAddRow).w(w).s(0, name));
    }

    fn list_add_row(&self, w: W, icon: i32, name: &[u32], size: &[u32], date: &[u32]) {
        self.run(
            Cmd::new(Op::MlAddRow)
                .w(w)
                .i(0, 1)
                .i(1, icon)
                .s(0, name)
                .s(1, size)
                .s(2, date),
        );
    }

    fn text_length(&self, text: &[u32]) -> f32 {
        self.run(Cmd::new(Op::TextLen).s(0, text)).f[0]
    }

    fn font_size(&self) -> [f32; 2] {
        let f = self.run(Cmd::new(Op::FontSize)).f;
        [f[0], f[1]]
    }

    fn color_read(&self, src: usize) -> [f32; 4] {
        self.run(Cmd::new(Op::ColorRead).p(0, src)).f
    }

    fn color_write(&self, dest: usize, c: [f32; 4]) {
        self.run(
            Cmd::new(Op::ColorWrite)
                .p(0, dest)
                .f(0, c[0])
                .f(1, c[1])
                .f(2, c[2])
                .f(3, c[3]),
        );
    }

    fn fb_load_gfx(&self) {
        self.run(Cmd::new(Op::FpLoadGfx));
    }

    fn fb_nav_up(&self) {
        self.run(Cmd::new(Op::FbNavUp));
    }

    fn fb_nav_to(&self, path: &[u32]) -> bool {
        self.run(Cmd::new(Op::FbNavTo).s(0, path)).i != 0
    }

    fn fb_full_path(&self) -> Vec<u32> {
        copy_str(&self.run(Cmd::new(Op::FbFullPath)), 0)
    }

    fn fb_path_len(&self) -> usize {
        len(&self.run(Cmd::new(Op::FbPathCount)))
    }

    fn fb_path_pop(&self, n: usize) {
        self.run(Cmd::new(Op::FbPathPop).i(0, idx(n)));
    }

    fn fb_path_clear(&self) {
        self.run(Cmd::new(Op::FbPathClear));
    }

    fn fb_path_entry(&self, i: i32) -> Vec<u32> {
        copy_str(&self.run(Cmd::new(Op::FbPathEntry).i(0, i)), 0)
    }

    fn fb_dirs(&self) -> (bool, bool) {
        let bits = self.run(Cmd::new(Op::FbDirs)).i;
        (bits & 1 != 0, bits & 2 != 0)
    }

    fn fb_cat_count(&self) -> usize {
        len(&self.run(Cmd::new(Op::FbCatCount)))
    }

    fn fb_cat_name(&self, i: usize) -> Vec<u32> {
        copy_str(&self.run(Cmd::new(Op::FbCatName).i(0, idx(i))), 0)
    }

    fn fb_cat_filter_count(&self, i: usize) -> usize {
        len(&self.run(Cmd::new(Op::FbCatFilterCount).i(0, idx(i))))
    }

    fn fb_cat_filter(&self, i: usize, j: usize) -> Vec<u32> {
        copy_str(
            &self.run(Cmd::new(Op::FbCatFilter).i(0, idx(i)).i(1, idx(j))),
            0,
        )
    }

    fn fb_init(&self) {
        self.run(Cmd::new(Op::FbInit));
    }

    fn fb_root_count(&self) -> usize {
        len(&self.run(Cmd::new(Op::FbRootCount)))
    }

    fn fb_root(&self, i: usize) -> Vec<u32> {
        copy_str(&self.run(Cmd::new(Op::FbRoot).i(0, idx(i))), 0)
    }

    fn fb_list(&self, filter: i32) -> usize {
        len(&self.run(Cmd::new(Op::FbList).i(0, filter)))
    }

    fn fb_row(&self, i: usize) -> FbRow {
        let r = self.run(Cmd::new(Op::FbRow).i(0, idx(i)));
        FbRow {
            icon: r.i,
            name: copy_str(&r, 0),
            size: copy_str(&r, 1),
            date: copy_str(&r, 2),
        }
    }

    fn file_exists(&self, path: &[u32]) -> bool {
        self.run(Cmd::new(Op::FileExists).s(0, path)).i != 0
    }

    fn folder_exists(&self, path: &[u32]) -> bool {
        self.run(Cmd::new(Op::FolderExists).s(0, path)).i != 0
    }

    fn save_dest(&self, path: &[u32]) {
        self.run(Cmd::new(Op::SaveDest).s(0, path));
    }

    fn load_dest(&self, path: &[u32]) {
        self.run(Cmd::new(Op::LoadDest).s(0, path));
    }
}
