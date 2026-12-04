mod list_direct {
    use super::super::gw;
    use super::super::gw_h20::{self, KIND_LIST, P};
    use super::super::gw_items as gi;
    use super::super::h20_list as l;

    #[test]
    fn multi_select_toggle_and_clear() {
        let mut shell = Box::new([0usize; 2]);
        let w = shell.as_ptr() as usize;
        shell[1] = gw::new_gw(w, 0, std::ptr::null_mut(), std::ptr::null_mut()) as usize;
        gw_h20::set_kind(w, KIND_LIST, 0, 0);
        for _ in 0..6 {
            gi::add(w, &[]);
        }
        let Some(P::List(p)) = gw_h20::ptr(w) else {
            panic!("list state missing");
        };
        unsafe {
            (*p).list.allow_multi = true;
            l::set_selected_item(p, 2, false, false, 1, true);
            assert_eq!(l::selected_item(p), 2);
            l::set_selected_item(p, 4, false, false, 1, false);
            assert_eq!(l::multi_selection_num(p), 2);
            assert_eq!(l::multi_selection(p, 1), 4);
            l::set_selected_item(p, 2, false, false, 1, false);
            assert_eq!(l::multi_selection_num(p), 1);
            l::clear_selection(p);
            assert_eq!(l::multi_selection_num(p), 0);
            assert_eq!(l::selected_item(p), -1);
        }
        for i in 0..6 {
            assert!(!gi::ohpl_gwi_selected(gi::get(w, i)));
        }
    }
}

mod widgets_direct {
    use super::super::gw;
    use super::super::gw_h20::{
        self, KIND_COMBO, KIND_TAB, KIND_TABFRAME, KIND_TABLABEL, KIND_TEXTBOX, P,
    };
    use super::super::gw_items as gi;
    use super::super::gw_menu::{self as gm, KIND_CTX, KIND_ITEM};
    use super::super::h20_combo as cb;
    use super::super::h20_list::MSG_SELECTION_CHANGE;
    use super::super::h20_menu as mn;
    use super::super::h20_tab as tb;
    use super::super::h20_text as tx;
    use super::super::set::{Msg, W};
    use std::cell::RefCell;
    use std::ffi::c_void;

    thread_local! {
        static EVENTS: RefCell<Vec<(W, usize, i32)>> = const { RefCell::new(Vec::new()) };
    }

    extern "C" fn record(obj: *mut c_void, w: W, d: *const Msg) -> bool {
        let val = unsafe { d.as_ref() }.map_or(-1, Msg::val);
        EVENTS.with(|e| e.borrow_mut().push((w, obj as usize, val)));
        true
    }

    const MSG_BUTTON_PRESSED: i32 = 11;

    fn events() -> Vec<(W, usize, i32)> {
        EVENTS.with(|e| std::mem::take(&mut *e.borrow_mut()))
    }

    fn ws(s: &str) -> Vec<u32> {
        s.chars().map(u32::from).collect()
    }

    fn widget(kind: i32, a: i32, ctr: W) -> W {
        let shell = Box::leak(Box::new([0usize; 2]));
        let w = shell.as_ptr() as usize;
        shell[1] = gw::new_gw(w, 0, std::ptr::null_mut(), std::ptr::null_mut()) as usize;
        if kind >= KIND_ITEM {
            gm::set_kind(w, kind, ctr);
        } else {
            gw_h20::set_kind(w, kind, a, ctr);
        }
        w
    }

    #[test]
    fn text_box_numeric_and_length() {
        let n = widget(KIND_TEXTBOX, 1, 0);
        let t = widget(KIND_TEXTBOX, 0, 0);
        let (Some(P::Text(np)), Some(P::Text(tp))) = (gw_h20::ptr(n), gw_h20::ptr(t)) else {
            panic!("text state missing");
        };
        unsafe {
            tx::set_numeric_value(np, 2.5);
            assert_eq!(tx::numeric_value(np), 2.5);
            gw::set_text(t, &ws("hello world"));
            tx::set_max_text_length(tp, 5);
            assert_eq!(gw::text(t), ws("hello"));
            tx::set_max_text_length(tp, -1);
            assert_eq!(gw::text(t), ws("hello"));
        }
    }

    #[test]
    fn combo_selection_sets_text_and_reports_once() {
        let w = widget(KIND_COMBO, 0, 0);
        for s in ["red", "green", "blue"] {
            gi::add(w, &ws(s));
        }
        gw::add_callback(
            w,
            MSG_SELECTION_CHANGE,
            MSG_SELECTION_CHANGE as *mut c_void,
            record,
        );
        let Some(P::Combo(c)) = gw_h20::ptr(w) else {
            panic!("combo state missing");
        };
        events();
        unsafe {
            cb::set_selected_item(c, 1, false, true);
            assert_eq!(gw::text(w), ws("green"));
            assert_eq!(events(), [(w, 26, 1)]);
            cb::set_selected_item(c, 2, false, false);
            assert_eq!(gw::text(w), ws("blue"));
            assert!(events().is_empty());
            cb::set_selected_item(c, 7, false, true);
            assert_eq!(gw::text(w), ws("blue"));
            assert!(events().is_empty());
        }
    }

    #[test]
    fn tab_frame_brings_tab_to_top() {
        let f = widget(KIND_TABFRAME, 0, 0);
        let Some(P::TabFrame(fp)) = gw_h20::ptr(f) else {
            panic!("frame state missing");
        };
        gw::add_callback(
            f,
            MSG_SELECTION_CHANGE,
            MSG_SELECTION_CHANGE as *mut c_void,
            record,
        );
        let mut tabs = Vec::new();
        let mut frames = Vec::new();
        for _ in 0..3 {
            let t = widget(KIND_TAB, 0, f);
            let label = widget(KIND_TABLABEL, 0, 0);
            let frame = widget(0, 0, 0);
            let (Some(P::Tab(ts)), Some(P::TabLabel(ls))) = (gw_h20::ptr(t), gw_h20::ptr(label))
            else {
                panic!("tab state missing");
            };
            unsafe {
                (*ts).label = label;
                (*ts).frame = frame;
                (*ts).ls = ls;
                (*(*fp).tabs).push(t);
            }
            tabs.push(t);
            frames.push(frame);
        }
        let shown = |i: usize| gw::is_visible(frames[i]) && gw::is_enabled(frames[i]);
        unsafe {
            tb::set_tab_on_top_by_index(fp, 0);
            tb::set_tab_on_top_by_index(fp, 2);
            assert_eq!(tb::tab_on_top_index(fp), 2);
            assert_eq!(events(), [(f, 26, 0), (f, 26, 2)]);
            assert!(!shown(0) && shown(2));
            let z: Vec<f32> = tabs.iter().map(|t| gw::global_position(*t).z).collect();
            assert!(z[2] > z[0] && z[0] == z[1], "{z:?}");
            tb::set_tab_on_top_by_index(fp, 5);
            tb::set_tab_on_top_by_index(fp, 2);
            assert_eq!(tb::tab_on_top_index(fp), 2);
            assert!(events().is_empty());
        }
    }

    #[test]
    fn menu_item_press_needs_highlight_and_text() {
        let m = widget(KIND_CTX, 0, 0);
        let i = widget(KIND_ITEM, 0, m);
        gw::attach_child_base(m, i);
        gw::add_callback(
            i,
            MSG_BUTTON_PRESSED,
            MSG_BUTTON_PRESSED as *mut c_void,
            record,
        );
        let item = gm::state(i) as *mut mn::Item;
        let d = Msg::with_val(3);
        events();
        unsafe {
            gm::set_highlight(m, i);
            assert!(!mn::item_on_mouse_up(item, &d), "separator pressed");
            gw::set_text(i, &ws("Open"));
            gm::set_highlight(m, 0);
            assert!(!mn::item_on_mouse_up(item, &d), "pressed without highlight");
            assert!(events().is_empty());
            gm::set_highlight(m, i);
            assert!(mn::item_on_mouse_up(item, &d));
            assert_eq!(events(), [(i, 11, 3)]);
        }
    }
}
