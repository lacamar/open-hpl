use super::h4_ops::{delete_virtual, virtual_fn};
use super::vars::for_each_child;
use crate::hplmap::abi::{LogKind, engine_log};
use crate::physics::cxx::{CxxStr, CxxView, cxx, val_member};
use crate::string;
use crate::string_ffi::units;
use crate::system::ser_file::{narrow, xml_dump};
use crate::types::{Color, Vector2f, Vector3f};
use crate::xml::{DOC, Doc, NodeId, c_str};
use std::ffi::{CStr, OsStr, c_char, c_void};
use std::io::{Read, Write};
use std::os::fd::IntoRawFd;
use std::os::unix::ffi::OsStrExt;

type Ptr = *mut c_void;

const KIND: usize = 8;
const VALUE: usize = 16;
const CHILDREN: usize = 56;
const CHILD_COUNT: usize = 72;
const ATTR_HEADER: usize = 88;
const ATTR_COUNT: usize = 120;
const PATH: usize = 128;
const ERROR_DESC: usize = 160;
const ERROR_ROW: usize = 192;
const ERROR_COL: usize = 196;

const LIST_NODE_SIZE: usize = 24;
const MAP_NODE_SIZE: usize = 96;
const MAP_KEY: usize = 32;
const MAP_VALUE: usize = 64;

const LOAD_DATA_FROM_FILE: usize = 4;
const SAVE_DATA_TO_FILE: usize = 5;

#[repr(C)]
struct MapLinks {
    color: i32,
    parent: *mut MapLinks,
    left: *mut MapLinks,
    right: *mut MapLinks,
}

unsafe extern "C" {
    fn close(fd: i32) -> i32;
    #[link_name = "_Znwm"]
    fn cxx_new(size: usize) -> Ptr;
    #[link_name = "_ZdlPvm"]
    fn cxx_delete(p: *mut u8, size: usize);
    #[link_name = "_ZNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEC1EPKcmRKS3_"]
    fn string_construct(s: *mut CxxStr, p: *const u8, n: usize, alloc: *const u8);
    #[link_name = "_ZNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEE6assignEPKcm"]
    fn string_assign(s: *mut CxxStr, p: *const u8, n: usize) -> *mut CxxStr;
    #[link_name = "_ZNSt7__cxx1112basic_stringIwSt11char_traitsIwESaIwEE9_M_assignERKS4_"]
    fn wstring_assign(s: *mut u8, other: *const CxxStr);
    #[link_name = "_ZNSt8__detail15_List_node_base7_M_hookEPS0_"]
    fn list_hook(node: *mut u8, before: *const u8);
    #[link_name = "_ZSt29_Rb_tree_insert_and_rebalancebPSt18_Rb_tree_node_baseS0_RS_"]
    fn map_insert(left: bool, node: *mut MapLinks, parent: *mut MapLinks, header: *mut MapLinks);
    #[link_name = "_ZSt18_Rb_tree_incrementPKSt18_Rb_tree_node_base"]
    fn map_next(node: *const MapLinks) -> *const MapLinks;
    #[link_name = "_ZN3hpl8iXmlNode18CreateChildElementERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE"]
    fn create_child_element(this: *const u8, name: *const CxxStr) -> *const u8;
}

unsafe fn string_at<'a>(p: *const u8, off: usize) -> &'a [u8] {
    unsafe { CxxStr::bytes(p.add(off).cast()) }
}

unsafe fn assign_at(p: *const u8, off: usize, value: &[u8]) {
    unsafe { string_assign(p.add(off).cast_mut().cast(), value.as_ptr(), value.len()) };
}

unsafe fn to_element(this: *const u8) -> *const u8 {
    if unsafe { val_member::<i32>(this, KIND) } == 0 {
        this
    } else {
        std::ptr::null()
    }
}

unsafe fn first_element(this: *const u8, name: Option<&[u8]>) -> *const u8 {
    unsafe {
        let mut found: *const u8 = std::ptr::null();
        for_each_child(this, |child| {
            if found.is_null()
                && !to_element(child).is_null()
                && name.is_none_or(|n| string_at(child, VALUE) == n)
            {
                found = child;
            }
        });
        found
    }
}

unsafe fn add_child(this: *const u8, child: *const u8) {
    unsafe {
        let node = cxx_new(LIST_NODE_SIZE).cast::<u8>();
        node.add(16).cast::<*const u8>().write(child);
        list_hook(node, this.add(CHILDREN));
        *this.add(CHILD_COUNT).cast_mut().cast::<usize>() += 1;
    }
}

unsafe fn destroy_children(this: *const u8) {
    unsafe {
        let head = this.add(CHILDREN).cast_mut();
        let mut node = val_member::<*mut u8>(head, 0);
        while node != head {
            let next = val_member::<*mut u8>(node, 0);
            delete_virtual(val_member(node, 16));
            cxx_delete(node, LIST_NODE_SIZE);
            node = next;
        }
        head.cast::<[*mut u8; 2]>().write([head; 2]);
        this.add(CHILD_COUNT).cast_mut().cast::<usize>().write(0);
    }
}

unsafe fn map_header(this: *const u8) -> *mut MapLinks {
    unsafe { this.add(ATTR_HEADER).cast_mut().cast() }
}

unsafe fn map_key<'a>(node: *const MapLinks) -> &'a [u8] {
    unsafe { string_at(node.cast(), MAP_KEY) }
}

unsafe fn for_each_attribute(this: *const u8, mut each: impl FnMut(&[u8], &[u8])) {
    unsafe {
        let header = map_header(this).cast_const();
        let mut node = (*header).left.cast_const();
        while node != header {
            each(map_key(node), string_at(node.cast(), MAP_VALUE));
            node = map_next(node);
        }
    }
}

unsafe fn map_find(this: *const u8, name: &[u8]) -> Result<*mut MapLinks, (*mut MapLinks, bool)> {
    unsafe {
        let header = map_header(this);
        let (mut parent, mut left) = (header, true);
        let mut node = (*header).parent;
        while !node.is_null() {
            let key = map_key(node);
            if name == key {
                return Ok(node);
            }
            parent = node;
            left = name < key;
            node = if left { (*node).left } else { (*node).right };
        }
        Err((parent, left))
    }
}

unsafe fn attribute_ptr(this: *const u8, name: &[u8]) -> *const c_char {
    unsafe {
        match map_find(this, name) {
            Ok(node) => val_member(node.cast(), MAP_VALUE),
            Err(_) => std::ptr::null(),
        }
    }
}

unsafe fn attribute<'a>(this: *const u8, name: &[u8]) -> Option<&'a CStr> {
    unsafe {
        let p = attribute_ptr(this, name);
        (!p.is_null()).then(|| CStr::from_ptr(p))
    }
}

unsafe fn set_attribute(this: *const u8, name: &[u8], value: &[u8]) {
    unsafe {
        match map_find(this, name) {
            Ok(node) => assign_at(node.cast(), MAP_VALUE, value),
            Err((parent, left)) => {
                let node = cxx_new(MAP_NODE_SIZE).cast::<u8>();
                for (off, s) in [(MAP_KEY, name), (MAP_VALUE, value)] {
                    string_construct(node.add(off).cast(), s.as_ptr(), s.len(), s.as_ptr());
                }
                map_insert(left, node.cast(), parent, map_header(this));
                *this.add(ATTR_COUNT).cast_mut().cast::<usize>() += 1;
            }
        }
    }
}

unsafe fn floats_or<const N: usize>(
    this: *const u8,
    name: *const CxxStr,
    default: [f32; N],
) -> [f32; N] {
    let mut out = [0.0; N];
    unsafe {
        match attribute(this, CxxStr::bytes(name)) {
            Some(v) if string::floats_exact(v.to_bytes(), &mut out) => out,
            _ => default,
        }
    }
}

unsafe fn create_from_file(this: *const u8, path: *const CxxStr) -> bool {
    unsafe {
        let load: unsafe extern "C" fn(Ptr, *const CxxStr) -> bool =
            virtual_fn(this.cast_mut().cast(), LOAD_DATA_FROM_FILE);
        let loaded = load(this.cast_mut().cast(), path);
        if !loaded {
            let mut msg = b"Failed parsing of XML document ".to_vec();
            msg.extend(string::wide_to_utf8(CxxStr::wide(path)));
            msg.extend(
                format!(
                    " in line {}, column {}: ",
                    val_member::<i32>(this, ERROR_ROW),
                    val_member::<i32>(this, ERROR_COL)
                )
                .into_bytes(),
            );
            msg.extend_from_slice(c_str(string_at(this, ERROR_DESC)));
            msg.push(b'\n');
            engine_log(LogKind::Log, &msg);
        }
        wstring_assign(this.add(PATH).cast_mut(), path);
        loaded
    }
}

unsafe fn save_to_file(this: *const u8, path: *const CxxStr) -> bool {
    unsafe {
        let save: unsafe extern "C" fn(Ptr, *const CxxStr) -> bool =
            virtual_fn(this.cast_mut().cast(), SAVE_DATA_TO_FILE);
        save(this.cast_mut().cast(), path)
    }
}

unsafe fn object(this: *const u8) -> *const u8 {
    this
}

cxx! { object;
    "_ZN3hpl8iXmlNode9ToElementEv" xml_to_element[this, node]() -> *const u8 => to_element(node);
    "_ZN3hpl8iXmlNode15GetFirstElementEv" xml_first_element[this, node]() -> *const u8 => first_element(node, None);
    "_ZN3hpl8iXmlNode15GetFirstElementERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE" xml_first_named_element[this, node](n: *const CxxStr) -> *const u8 => first_element(node, Some(CxxStr::bytes(n)));
    "_ZN3hpl8iXmlNode8AddChildEPS0_" xml_add_child[this, node](child: *const u8) => add_child(node, child);
    "_ZN3hpl8iXmlNode15DestroyChildrenEv" xml_destroy_children[this, node]() => destroy_children(node);
    "_ZN3hpl11cXmlElement12GetAttributeERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE" xml_get_attribute[this, el](n: *const CxxStr) -> *const c_char => attribute_ptr(el, CxxStr::bytes(n));
    "_ZN3hpl11cXmlElement12SetAttributeERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEPKc" xml_set_attribute[this, el](n: *const CxxStr, v: *const c_char) => set_attribute(el, CxxStr::bytes(n), CStr::from_ptr(v).to_bytes());
    "_ZN3hpl11cXmlElement17GetAttributeFloatERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEf" xml_get_float[this, el](n: *const CxxStr, d: f32) -> f32 => attribute(el, CxxStr::bytes(n)).map_or(d, |v| string::to_float(v.as_ptr()));
    "_ZN3hpl11cXmlElement15GetAttributeIntERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEi" xml_get_int[this, el](n: *const CxxStr, d: i32) -> i32 => attribute(el, CxxStr::bytes(n)).map_or(d, |v| string::to_int(v.as_ptr()));
    "_ZN3hpl11cXmlElement16GetAttributeBoolERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEb" xml_get_bool[this, el](n: *const CxxStr, d: bool) -> bool => attribute(el, CxxStr::bytes(n)).map_or(d, |v| string::to_bool(v.to_bytes()));
    "_ZN3hpl11cXmlElement17GetAttributeColorERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEERKNS_6cColorE" xml_get_color[this, el](n: *const CxxStr, d: *const Color) -> Color => {
        let d = *d;
        let [r, g, b, a] = floats_or(el, n, [d.r, d.g, d.b, d.a]);
        Color { r, g, b, a }
    };
    "_ZN3hpl12iXmlDocument14CreateFromFileERKNSt7__cxx1112basic_stringIwSt11char_traitsIwESaIwEEE" xml_create_from_file[this, doc](path: *const CxxStr) -> bool => create_from_file(doc, path);
    "_ZN3hpl12iXmlDocument10SaveToFileERKNSt7__cxx1112basic_stringIwSt11char_traitsIwESaIwEEE" xml_save_to_file[this, doc](path: *const CxxStr) -> bool => save_to_file(doc, path);
    "_ZN3hpl16cXmlDocumentTiny12SaveToStringEPNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE" tiny_save_to_string[this, doc](out: *mut CxxStr) => save_to_string(doc, out);
    "_ZN3hpl16cXmlDocumentTiny16CreateFromStringERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE" tiny_create_from_string[this, doc](data: *const CxxStr) -> bool => create_from_string(doc, data);
    "_ZN3hpl16cXmlDocumentTiny16LoadDataFromFileERKNSt7__cxx1112basic_stringIwSt11char_traitsIwESaIwEEE" tiny_load_file[this, doc](path: *const CxxStr) -> bool => load_data_from_file(doc, path);
    "_ZN3hpl16cXmlDocumentTiny14SaveDataToFileERKNSt7__cxx1112basic_stringIwSt11char_traitsIwESaIwEEE" tiny_save_file[this, doc](path: *const CxxStr) -> bool => save_data_to_file(doc, path);
}

unsafe extern "C" fn get_string(
    this: *const u8,
    n: *const CxxStr,
    d: *const CxxStr,
    out: *mut u8,
) -> *mut u8 {
    unsafe {
        let v = attribute(this, CxxStr::bytes(n)).map_or(CxxStr::bytes(d), CStr::to_bytes);
        string_construct(out.cast(), v.as_ptr(), v.len(), v.as_ptr());
    }
    out
}

unsafe extern "C" fn get_vector2f(
    this: *const u8,
    n: *const CxxStr,
    d: *const Vector2f,
    out: *mut Vector2f,
) -> *mut Vector2f {
    unsafe {
        let [x, y] = floats_or(this, n, [(*d).x, (*d).y]);
        out.write(Vector2f { x, y });
    }
    out
}

unsafe extern "C" fn get_vector3f(
    this: *const u8,
    n: *const CxxStr,
    d: *const Vector3f,
    out: *mut Vector3f,
) -> *mut Vector3f {
    unsafe {
        let [x, y, z] = floats_or(this, n, [(*d).x, (*d).y, (*d).z]);
        out.write(Vector3f { x, y, z });
    }
    out
}

super::vars::sret! {
    "_ZN3hpl11cXmlElement18GetAttributeStringERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEES8_" => get_string as get_string_sret;
    "_ZN3hpl11cXmlElement20GetAttributeVector2fERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEERKNS_8cVector2IfEE" => get_vector2f as get_vector2f_sret;
    "_ZN3hpl11cXmlElement20GetAttributeVector3fERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEERKNS_8cVector3IfEE" => get_vector3f as get_vector3f_sret;
}

type Visit = Option<unsafe extern "C" fn(Ptr, NodeId, *const u8)>;

unsafe fn build(doc: &mut Doc, parent: NodeId, el: *const u8, visit: Visit, ctx: Ptr) -> NodeId {
    unsafe {
        let id = doc.add_element(parent, string_at(el, VALUE));
        if let Some(visit) = visit {
            visit(ctx, id, el);
        }
        for_each_attribute(el, |n, v| doc.set_attribute(id, n, v));
        for_each_child(el, |child| {
            build(doc, id, child, visit, ctx);
        });
        id
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn ohpl_xml_doc_build(
    doc: *mut Doc,
    root: *const u8,
    visit: Visit,
    ctx: Ptr,
) -> NodeId {
    unsafe { build(&mut *doc, DOC, root, visit, ctx) }
}

unsafe fn load(doc: &Doc, id: NodeId, el: *const u8) {
    unsafe {
        for a in doc.attrs(id) {
            set_attribute(el, c_str(&a.name), c_str(&a.value));
        }
        if let Some(t) = doc.text(id) {
            set_attribute(el, b"_Text", c_str(units(t.as_ptr(), t.len())));
        }
        let mut next = doc.first_child_element(id, None);
        while let Some(e) = next {
            let name = CxxView::new(c_str(&doc.node(e).value));
            load(doc, e, create_child_element(el, name.as_cxx()));
            next = doc.next_sibling_element(e, None);
        }
    }
}

unsafe fn load_tree(doc: &Doc, root: *const u8) -> bool {
    unsafe {
        destroy_children(root);
        let Some(id) = doc.first_child_element(DOC, None) else {
            return false;
        };
        assign_at(root, VALUE, c_str(&doc.node(id).value));
        load(doc, id, root);
        true
    }
}

unsafe fn load_result(doc: &Doc, loaded: bool, this: *const u8) -> bool {
    unsafe {
        let (row, col, desc) = if !loaded {
            let e = doc.error_info();
            (e.row, e.col, e.desc.to_string())
        } else if load_tree(doc, this) {
            return true;
        } else {
            (0, 0, "No root element".to_string())
        };
        assign_at(this, ERROR_DESC, desc.as_bytes());
        this.add(ERROR_ROW).cast_mut().cast::<i32>().write(row);
        this.add(ERROR_COL).cast_mut().cast::<i32>().write(col);
        false
    }
}

unsafe fn save_to_string(this: *const u8, out: *mut CxxStr) {
    unsafe {
        let mut doc = Doc::new();
        build(&mut doc, DOC, this, None, std::ptr::null_mut());
        let text = doc.print_stream();
        string_assign(out, text.as_ptr(), text.len());
        xml_dump("string", &text);
    }
}

unsafe fn create_from_string(this: *const u8, data: *const CxxStr) -> bool {
    unsafe {
        let mut doc = Doc::new();
        doc.parse(c_str(CxxStr::bytes(data)));
        let loaded = !doc.error();
        load_result(&doc, loaded, this)
    }
}

unsafe fn load_data_from_file(this: *const u8, path: *const CxxStr) -> bool {
    unsafe {
        let mut doc = Doc::new();
        let path = narrow(CxxStr::wide(path));
        let loaded = match std::fs::File::open(OsStr::from_bytes(&path)) {
            Ok(mut file) => {
                let mut data = Vec::new();
                let read_ok = file.read_to_end(&mut data).is_ok();
                doc.load(&data, read_ok)
            }
            Err(_) => false,
        };
        load_result(&doc, loaded, this)
    }
}

unsafe fn save_data_to_file(this: *const u8, path: *const CxxStr) -> bool {
    unsafe {
        let path = CxxStr::wide(path);
        if path.is_empty() {
            return false;
        }
        let mut doc = Doc::new();
        build(&mut doc, DOC, this, None, std::ptr::null_mut());
        let tmp = [path, &b".tmp".map(u32::from)].concat();
        let tmp = narrow(&tmp);
        let tmp = OsStr::from_bytes(&tmp);
        let Ok(mut file) = std::fs::File::create(tmp) else {
            return false;
        };
        let out = doc.print_file();
        let written = file.write_all(&out).is_ok();
        let closed = close(file.into_raw_fd()) == 0;
        xml_dump("file", &out);
        if written && closed && std::fs::rename(tmp, OsStr::from_bytes(&narrow(path))).is_ok() {
            return true;
        }
        let _ = std::fs::remove_file(tmp);
        false
    }
}
