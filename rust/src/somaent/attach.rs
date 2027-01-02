use super::driver::{Arg, Text};
use super::geom;
use super::logic;
use super::methods::{AttachParts, bodies_of, bytes, mh, names, socket_matrix};
use super::natives::host;
use crate::math::{IDENTITY, Matrixf, matrix_inverse, matrix_mul};
use std::ffi::c_void;

type P = *mut c_void;

#[derive(Clone, Default)]
pub struct Attachment {
    parent: Vec<u8>,
    body: usize,
    socket: Vec<u8>,
    use_rotation: bool,
    locked: bool,
    parent_prev: Matrixf,
    offset: Matrixf,
}

#[repr(C)]
pub struct AttachState {
    pub(super) parent: Text,
    pub(super) socket: Text,
    pub(super) body: P,
    pub(super) parent_prev: Matrixf,
    pub(super) offset: Matrixf,
    pub(super) use_rotation: bool,
    pub(super) locked: bool,
}

fn matrix_of(ent: P) -> Matrixf {
    let mut m = Matrixf::default();
    unsafe { (host().get_matrix)(ent, &mut m) };
    m
}

fn parent_of(name: &[u8]) -> P {
    let map = unsafe { (host().map_or_current)(std::ptr::null_mut()) };
    if map == 0 {
        return std::ptr::null_mut();
    }
    unsafe { &*(host().roster)(map) }.by_name(name) as P
}

fn parent_matrix(a: &Attachment) -> Option<Matrixf> {
    let parent = parent_of(&a.parent);
    if parent.is_null() {
        return None;
    }
    if a.body != 0 {
        let body = a.body as P;
        if !bodies_of(parent).contains(&body) {
            return None;
        }
        let mut m = Matrixf::default();
        unsafe { (mh().local_matrix)(body, &mut m) };
        return Some(m);
    }
    (!a.socket.is_empty())
        .then(|| socket_matrix(parent, &a.socket))
        .flatten()
        .or_else(|| Some(matrix_of(parent)))
}

fn body_by_name(ent: P, name: &[u8]) -> P {
    bodies_of(ent)
        .iter()
        .copied()
        .find(|&b| logic::body_name_matches(bytes(unsafe { (mh().body_name)(b) }), name))
        .unwrap_or(std::ptr::null_mut())
}

fn attach_to(
    ent: P,
    parent: P,
    body: P,
    socket: &[u8],
    use_rotation: bool,
    snap: bool,
    locked: bool,
) {
    names(ent).attach = None;
    if parent.is_null() || parent == ent {
        return;
    }
    let mut a = Attachment {
        parent: names(parent).name().to_vec(),
        socket: socket.to_vec(),
        use_rotation,
        locked,
        ..Attachment::default()
    };
    if socket.is_empty() {
        let body = if body.is_null() {
            unsafe { (mh().main_body)(parent) }
        } else {
            body
        };
        a.body = body as usize;
    } else if socket_matrix(parent, socket).is_none() {
        let message = [
            b"SOMA: socket '",
            socket,
            b"' not found on '",
            &a.parent,
            b"'\n",
        ]
        .concat();
        unsafe { (mh().warning)(Text::new(&message)) };
    }
    let mtx = parent_matrix(&a).unwrap_or(IDENTITY);
    if snap {
        unsafe { (mh().set_matrix)(ent, &mtx) };
    }
    a.parent_prev = mtx;
    if locked {
        a.offset = geom::relative_matrix(&mtx, &matrix_of(ent));
    }
    names(ent).attach = Some(Box::new(a));
}

fn update(ent: P) {
    let mut parts = AttachParts::default();
    unsafe { (mh().attach_parts)(ent, &mut parts) };
    if parts.camera != 0 {
        unsafe { (mh().set_entity_matrix)(parts.camera as P, &matrix_of(ent)) };
    }
    let Some(a) = names(ent).attach.as_deref() else {
        return;
    };
    let Some(parent) = parent_matrix(a) else {
        names(ent).attach = None;
        return;
    };
    let old = matrix_of(ent);
    let Some(new) = geom::attachment_step(
        &parent,
        &a.parent_prev,
        &a.offset,
        &old,
        a.use_rotation,
        a.locked,
    ) else {
        return;
    };
    unsafe { (mh().set_matrix)(ent, &new) };
    if let Some(a) = names(ent).attach.as_deref_mut() {
        a.parent_prev = parent;
    }
    for &b in bodies_of(ent) {
        unsafe { (mh().enable_body)(b) };
    }
    let mut add = matrix_mul(&matrix_of(ent), &matrix_inverse(&old));
    let decl = Text::new(b"void OnAttachmentUpdate(const cMatrixf&in a_mtxTransformAdd)");
    let args = [Arg::address((&raw mut add).cast())];
    unsafe { (host().call_entity)(ent, decl, args.as_ptr(), args.len(), std::ptr::null_mut()) };
}

#[allow(clippy::missing_safety_doc)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_se_body_by_name(ent: P, name: Text) -> P {
    body_by_name(ent, bytes(name))
}

#[allow(clippy::missing_safety_doc)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_se_attach_to(
    ent: P,
    parent: P,
    body: P,
    socket: Text,
    use_rotation: bool,
    snap: bool,
    locked: bool,
) {
    attach_to(ent, parent, body, bytes(socket), use_rotation, snap, locked);
}

#[allow(clippy::missing_safety_doc)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_se_remove_attachment(ent: P) {
    names(ent).attach = None;
}

#[allow(clippy::missing_safety_doc)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_se_update_attachment(ent: P) {
    update(ent);
}

#[allow(clippy::missing_safety_doc)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_se_attachment_get(ent: P, out: *mut AttachState) -> bool {
    let Some(a) = names(ent).attach.as_deref() else {
        return false;
    };
    let state = AttachState {
        parent: Text::new(&a.parent),
        socket: Text::new(&a.socket),
        body: a.body as P,
        parent_prev: a.parent_prev,
        offset: a.offset,
        use_rotation: a.use_rotation,
        locked: a.locked,
    };
    unsafe { out.write(state) };
    true
}

#[allow(clippy::missing_safety_doc)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_se_attachment_set(ent: P, state: *const AttachState) {
    let s = unsafe { &*state };
    names(ent).attach = Some(Box::new(Attachment {
        parent: bytes(s.parent).to_vec(),
        body: s.body as usize,
        socket: bytes(s.socket).to_vec(),
        use_rotation: s.use_rotation,
        locked: s.locked,
        parent_prev: s.parent_prev,
        offset: s.offset,
    }));
}
