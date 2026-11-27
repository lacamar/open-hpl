use super::a7_area::{A7Area, Pod};
use super::aupd::{aop, bodies_in, body_at, host};
use super::mhandler::hop;
use super::mhost::op;
use super::mmap::M;
use crate::types::Vector3f;
use std::io::Write;
use std::sync::{Mutex, OnceLock};

const ENTITY_AREA: i32 = 1;
const ENTITY_ROPE: i32 = 3;
const AREA_STICKY: i32 = 4;
const AREA_ORDER: [i32; 6] = [3, 2, 4, 8, 5, 1];
const SLOT_FRAMES: i32 = 50;
const LAST_FRAME: i32 = 400;

struct State {
    frame: i32,
    targets: Vec<usize>,
}

static STATE: Mutex<State> = Mutex::new(State {
    frame: 0,
    targets: Vec::new(),
});

fn path() -> Option<&'static str> {
    static PATH: OnceLock<Option<String>> = OnceLock::new();
    PATH.get_or_init(|| {
        std::env::var("OHPL_A7B_DUMP")
            .ok()
            .filter(|p| !p.is_empty())
    })
    .as_deref()
}

struct AreaInfo {
    kind: i32,
    shell: usize,
    block: *mut A7Area,
}

fn area_info(entity: usize) -> AreaInfo {
    let r = host(aop::DUMP_AREA, |a| a.p[0] = entity);
    AreaInfo {
        kind: r.i[0],
        shell: r.p[1],
        block: r.p[2] as *mut A7Area,
    }
}

fn name_of(entity: usize) -> Vec<u8> {
    host(op::ENT_KIND, |a| a.p[0] = entity).ret_bytes(0)
}

fn active_of(entity: usize) -> bool {
    host(op::ENT_INFO, |a| a.p[0] = entity).i[0] != 0
}

fn pod_hex(block: *mut A7Area) -> String {
    let (p, n) = unsafe { ((*block).pod_ptr().cast::<u8>(), (*block).pod.block_size()) };
    unsafe { std::slice::from_raw_parts(p, n) }
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn body_entry(b: usize) -> Vec<u8> {
    let bd = body_at(b);
    let mut s = bd.name();
    s.extend_from_slice(
        format!(
            ":{}{}{}:{:.3}:{}",
            u8::from(bd.active()),
            u8::from(bd.is_character()),
            u8::from(bd.buoyancy_active()),
            f64::from(bd.mass()),
            u8::from(bd.gravity())
        )
        .as_bytes(),
    );
    s
}

fn area_line(out: &mut Vec<u8>, frame: i32, entity: usize) {
    let info = area_info(entity);
    let env = host(aop::ENV, |a| a.p[0] = info.shell);
    let (area_body, world) = (env.p[1], env.p[2]);
    let _ = write!(out, "{frame} ");
    out.extend_from_slice(&name_of(entity));
    let _ = write!(
        out,
        " t={} act={} pod={}",
        info.kind,
        u8::from(active_of(entity)),
        pod_hex(info.block)
    );
    let mut names: Vec<Vec<u8>> = bodies_in(world, area_body)
        .into_iter()
        .filter(|&b| b != area_body && body_at(b).collide())
        .map(body_entry)
        .collect();
    names.sort();
    out.extend_from_slice(b" ov=");
    for n in &names {
        out.extend_from_slice(n);
        out.push(b',');
    }
    let water = host(aop::DUMP_PLAYER, |a| a.i[0] = 0).i[1];
    let _ = write!(out, " water={water}");
    if info.kind == AREA_STICKY {
        let attached = unsafe {
            match &(*info.block).pod {
                Pod::Sticky(s) => s.attached_body,
                _ => 0,
            }
        };
        out.extend_from_slice(b" att=");
        out.extend_from_slice(&if attached == 0 {
            b"-".to_vec()
        } else {
            body_at(attached).name()
        });
    }
    out.push(b'\n');
}

fn rope_line(out: &mut Vec<u8>, frame: i32, entity: usize) {
    let _ = write!(out, "{frame} rope ");
    out.extend_from_slice(&name_of(entity));
    let _ = write!(out, " act={}", u8::from(active_of(entity)));
    let r = host(aop::DUMP_ROPE, |a| a.p[0] = entity);
    if r.i[0] != 0 {
        let f = |i: usize| f64::from(r.f.get(i).copied().unwrap_or(0.0));
        let _ = write!(
            out,
            " len={:.3} s={:.3},{:.3},{:.3} e={:.3},{:.3},{:.3}",
            f(0),
            f(1),
            f(2),
            f(3),
            f(4),
            f(5),
            f(6)
        );
    }
    out.push(b'\n');
}

pub fn tick(m: &M) {
    let Some(path) = path() else { return };
    if host(op::IS_CURRENT_MAP, |a| a.p[0] = m.cmap_ptr()).i[0] == 0 {
        return;
    }
    let mut st = STATE.lock().unwrap_or_else(|e| e.into_inner());
    st.frame += 1;
    let frame = st.frame;
    let entities = m.entities();
    let mut out = Vec::new();
    if frame == 1 {
        out.extend_from_slice(b"== ");
        out.extend_from_slice(&host(hop::MAP_NAME, |a| a.p[0] = m.cmap_ptr()).ret_bytes(0));
        out.push(b'\n');
        for kind in AREA_ORDER {
            let found = entities.iter().copied().find(|&e| {
                host(op::ENT_KIND, |a| a.p[0] = e).i[0] == ENTITY_AREA && area_info(e).kind == kind
            });
            st.targets.extend(found);
        }
    }
    let slot = frame.checked_div(SLOT_FRAMES).unwrap_or(0) - 1;
    if frame.checked_rem(SLOT_FRAMES) == Some(0)
        && let Some(&target) = usize::try_from(slot).ok().and_then(|s| st.targets.get(s))
    {
        let shell = area_info(target).shell;
        let body = host(aop::ENV, |a| a.p[0] = shell).p[1];
        let Vector3f { x, y, z } = body_at(body).world_position();
        host(aop::DUMP_PLAYER, |a| {
            a.i[0] = 1;
            a.f[0..3].copy_from_slice(&[x, y, z]);
        });
        let _ = write!(out, "{frame} move ");
        out.extend_from_slice(&name_of(target));
        out.push(b'\n');
    }
    if frame <= LAST_FRAME {
        for e in entities {
            match host(op::ENT_KIND, |a| a.p[0] = e).i[0] {
                ENTITY_AREA => area_line(&mut out, frame, e),
                ENTITY_ROPE => rope_line(&mut out, frame, e),
                _ => {}
            }
        }
    }
    drop(st);
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)
    {
        let _ = f.write_all(&out);
    }
}
