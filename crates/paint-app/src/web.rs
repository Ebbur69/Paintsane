//! The browser version: start-up in the page, and downloads of saved files.
//!
//! Files live in memory (`paint_core::fs`): a file opened in the browser is put there, and a
//! finished file written to the downloads folder is offered by the page as a download (on an
//! iPad: "Download" → Files).

use crate::settings::SettingsFile;
use crate::{i18n, pen, sai_ui, PaintApp};
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::path::Path;
use wasm_bindgen::prelude::Closure;
use wasm_bindgen::{JsCast, JsValue};

/// Former browser-storage (localStorage) key prefix: files kept there move to IndexedDB.
const STORE_PREFIX: &str = "gs-file:";

/// A Procreate-style finger gesture seen by the page, for the app to carry out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gesture {
    Undo,
    Redo,
    /// One finger held still: pick the colour under it (page pixels).
    Pick(f32, f32),
}

/// Fingers on the screen since the first touched: when, how many at most, how far they moved.
#[derive(Default)]
struct Taps {
    since: f64,
    most: usize,
    moved: f64,
    start: std::collections::HashMap<i32, (f64, f64)>,
    held: bool,
}

thread_local! {
    static GESTURE: Cell<Option<Gesture>> = const { Cell::new(None) };
    static GESTURES_ON: Cell<bool> = const { Cell::new(false) };
    /// One finger held still opens the quick menu (its own switch, apart from the gestures).
    static HOLD_MENU: Cell<bool> = const { Cell::new(false) };
    static TAPS: RefCell<Taps> = RefCell::new(Taps::default());
    static CTX: RefCell<Option<eframe::egui::Context>> = const { RefCell::new(None) };
    static STYLUS_SEEN: Cell<bool> = const { Cell::new(false) };
    /// The Pencil's touch events have carried a force: they give the pressure, not its pointer events.
    static TOUCH_FORCE: Cell<bool> = const { Cell::new(false) };
    static STYLUS_DOWN: RefCell<HashSet<i32>> = RefCell::new(HashSet::new());
    static FINGERS_DOWN: RefCell<HashSet<i32>> = RefCell::new(HashSet::new());
    /// Touches kept from egui (palm rejection), and the large ones (a resting hand) among them.
    static BLOCKED: RefCell<HashSet<i32>> = RefCell::new(HashSet::new());
    static PALMS: RefCell<HashSet<i32>> = RefCell::new(HashSet::new());
    /// When the Pencil last lifted: a hand landing just after a stroke is a palm, not a pan.
    static PENCIL_UP: Cell<Option<web_time::Instant>> = const { Cell::new(None) };
    /// A non-Apple pen (pointer events) is touching the screen.
    static PEN_POINTER_DOWN: Cell<bool> = const { Cell::new(false) };
    /// Apple Pencil hovering over the screen (iPad M2 and later): where, and when last seen.
    static HOVER: Cell<Option<(f32, f32, web_time::Instant)>> = const { Cell::new(None) };
    /// Every pen sample since the app last asked (CSS pixels and raw pressure): the browser hands
    /// the page one move per screen frame, but keeps the pen's other samples (the Apple Pencil
    /// gives 240 a second) as "coalesced events".
    static PEN_TRAIL: RefCell<Vec<(f32, f32, f32)>> = const { RefCell::new(Vec::new()) };
}

/// Touch radius (CSS px) above which a touch is taken for a resting hand.
const PALM_RADIUS: i32 = 28;

/// The main pointer is a finger (iPad, Android tablet, phone): CSS `pointer: coarse`.
pub fn touch_screen() -> bool {
    js_sys::eval("matchMedia('(pointer: coarse)').matches").ok().and_then(|v| v.as_bool()).unwrap_or(false)
}

/// Where the Apple Pencil hovers, in CSS pixels, if it does right now.
pub fn pen_hover() -> Option<(f32, f32)> {
    HOVER.get().filter(|h| h.2.elapsed().as_millis() < 400).map(|h| (h.0, h.1))
}

/// The pen samples gathered since the last call, oldest first, in CSS pixels with the browser's
/// raw pressure (0 when it gives none). Empty when the pen is up or the browser has no pen.
pub fn take_pen_trail() -> Vec<(f32, f32, f32)> {
    PEN_TRAIL.with(|t| std::mem::take(&mut *t.borrow_mut()))
}

/// Keeps the samples of one pen move: its coalesced events if the browser has them, else the
/// move itself.
fn record_pen_trail(e: &web_sys::PointerEvent) {
    let js: &JsValue = e.as_ref();
    let sample = |v: &JsValue| -> Option<(f32, f32, f32)> {
        Some((prop_f64(v, "clientX")? as f32, prop_f64(v, "clientY")? as f32, prop_f64(v, "pressure").unwrap_or(0.0) as f32))
    };
    let mut got: Vec<(f32, f32, f32)> = js_sys::Reflect::get(js, &JsValue::from_str("getCoalescedEvents"))
        .ok()
        .and_then(|f| f.dyn_into::<js_sys::Function>().ok())
        .and_then(|f| f.call0(js).ok())
        .and_then(|a| a.dyn_into::<js_sys::Array>().ok())
        .map(|a| a.iter().filter_map(|v| sample(&v)).collect())
        .unwrap_or_default();
    if got.is_empty() {
        got.extend(sample(js));
    }
    PEN_TRAIL.with(|t| {
        let mut t = t.borrow_mut();
        // a page that is not asking (hidden tab) must not grow it without end
        if t.len() < 4096 {
            t.extend(got);
        }
    });
}

/// Pencil hover: pointer events of type "pen" with no button pressed.
/// Also feeds pressure and tilt of pens that are not an Apple Pencil (Android S Pen and
/// other styluses, Windows Ink and drawing tablets in a PC browser) into the pen feed.
fn install_hover(feed: pen::PenFeed) {
    let Some(window) = web_sys::window() else { return };
    let handler = Closure::<dyn FnMut(web_sys::PointerEvent)>::new(move |e: web_sys::PointerEvent| {
        if e.pointer_type() != "pen" {
            return;
        }
        let kind = e.type_();
        match kind.as_str() {
            "pointerdown" => PEN_TRAIL.with(|t| t.borrow_mut().clear()),
            "pointermove" if e.buttons() != 0 => record_pen_trail(&e),
            _ => {}
        }
        // the Apple Pencil is read from its touch events (force, altitude), see install_pencil
        let apple = feed.lock().is_ok_and(|s| s.api == "Apple Pencil");
        // some browsers give the Apple Pencil's touches no force: then its pointer events carry it
        if apple && !TOUCH_FORCE.get() && e.buttons() != 0 && e.pressure() > 0.0 {
            if let Ok(mut s) = feed.lock() {
                s.pressure = (e.pressure() as f32).clamp(0.0, 1.0);
                s.at = Some(web_time::Instant::now());
            }
        }
        if !apple {
            let down = e.buttons() != 0 && kind != "pointerup" && kind != "pointercancel";
            if down {
                PEN_POINTER_DOWN.set(true);
            } else if PEN_POINTER_DOWN.get() {
                PEN_POINTER_DOWN.set(false);
                PENCIL_UP.set(Some(web_time::Instant::now()));
            }
            // a pen in use turns on palm rejection for fingers, as with the Apple Pencil
            STYLUS_SEEN.set(true);
            if let Ok(mut s) = feed.lock() {
                if down {
                    s.pressure = (e.pressure() as f32).clamp(0.0, 1.0);
                }
                let (tx, ty) = ((e.tilt_x() as f32).to_radians().tan(), (e.tilt_y() as f32).to_radians().tan());
                s.tilt = (tx.hypot(ty).atan().to_degrees() / 60.0).clamp(0.0, 1.0);
                s.tilt_heading = ty.atan2(tx);
                s.rotation = (e.twist() as f32 / 360.0).fract();
                // eraser end (button 5) or the barrel's eraser button
                s.eraser = e.buttons() & 32 != 0 || e.button() == 5;
                s.api = "Pointer Events";
                s.at = Some(web_time::Instant::now());
                if s.device.is_empty() {
                    s.device = "Pen".to_string();
                    s.info = "pen: browser pen (pressure, tilt)".to_string();
                }
            }
        }
        let hovering = kind == "pointermove" && e.buttons() == 0;
        HOVER.set(hovering.then(|| (e.client_x() as f32, e.client_y() as f32, web_time::Instant::now())));
        CTX.with(|c| {
            if let Some(c) = c.borrow().as_ref() {
                c.request_repaint();
            }
        });
    });
    let opts = web_sys::AddEventListenerOptions::new();
    opts.set_capture(true);
    opts.set_passive(true);
    for kind in ["pointermove", "pointerdown", "pointerup", "pointerleave", "pointercancel"] {
        let _ = window.add_event_listener_with_callback_and_add_event_listener_options(kind, handler.as_ref().unchecked_ref(), &opts);
    }
    handler.forget();
}

/// A finger (not the Pencil) is on the screen, the Pencil is not, and the Pencil has been
/// used on this page: the canvas then moves instead of drawing.
pub fn finger_pans() -> bool {
    STYLUS_SEEN.get() && STYLUS_DOWN.with(|s| s.borrow().is_empty()) && FINGERS_DOWN.with(|f| !f.borrow().is_empty())
}

/// Finger gestures on or off (Options → pen calibration; off unless the user turns them on).
pub fn set_gestures(on: bool, hold_menu: bool) {
    GESTURES_ON.set(on);
    HOLD_MENU.set(hold_menu);
}

/// The gesture to carry out, once.
pub fn take_gesture() -> Option<Gesture> {
    GESTURE.take()
}

/// The waiting gesture, left in place.
pub fn peek_pick() -> Option<Gesture> {
    GESTURE.get()
}

fn set_gesture(g: Gesture) {
    GESTURE.set(Some(g));
    CTX.with(|c| {
        if let Some(c) = c.borrow().as_ref() {
            c.request_repaint();
        }
    });
}

/// Fingers only (the Pencil draws): a quick two-finger tap undoes, three fingers redo, and one
/// finger held still for half a second picks the colour under it.
fn track_fingers(kind: &str, e: &web_sys::TouchEvent) {
    if !GESTURES_ON.get() && !HOLD_MENU.get() {
        return;
    }
    const HOLD_MS: i32 = 500;
    const STILL: f64 = 12.0;
    let now = js_sys::Date::now();
    let changed = e.changed_touches();
    let fingers: Vec<web_sys::Touch> = (0..changed.length()).filter_map(|i| changed.get(i)).filter(|t| prop_str(t.as_ref(), "touchType").as_deref() != Some("stylus")).collect();
    if fingers.is_empty() {
        return;
    }
    let down = FINGERS_DOWN.with(|f| f.borrow().len());
    TAPS.with(|taps| {
        let mut t = taps.borrow_mut();
        match kind {
            "touchstart" => {
                if t.start.is_empty() {
                    *t = Taps { since: now, ..Default::default() };
                }
                for f in &fingers {
                    t.start.insert(f.identifier(), (f.client_x() as f64, f.client_y() as f64));
                }
                t.most = t.most.max(down);
                if down == 1 && !STYLUS_DOWN.with(|s| !s.borrow().is_empty()) {
                    // one finger: a colour pick if it is still there and still in half a second
                    let (id, x, y) = (fingers[0].identifier(), fingers[0].client_x() as f32, fingers[0].client_y() as f32);
                    let since = t.since;
                    let check = Closure::once_into_js(move || {
                        let fire = TAPS.with(|taps| {
                            let mut t = taps.borrow_mut();
                            let ok = t.since == since && t.most == 1 && t.moved < STILL && t.start.contains_key(&id) && STYLUS_DOWN.with(|s| s.borrow().is_empty());
                            if ok {
                                t.held = true;
                            }
                            ok
                        });
                        if fire {
                            set_gesture(Gesture::Pick(x, y));
                        }
                    });
                    if let Some(w) = web_sys::window() {
                        let _ = w.set_timeout_with_callback_and_timeout_and_arguments_0(check.unchecked_ref(), HOLD_MS);
                    }
                }
            }
            "touchmove" => {
                for f in &fingers {
                    if let Some(&(x, y)) = t.start.get(&f.identifier()) {
                        let d = ((f.client_x() as f64 - x).powi(2) + (f.client_y() as f64 - y).powi(2)).sqrt();
                        t.moved = t.moved.max(d);
                    }
                }
            }
            _ => {
                if down == 0 {
                    let quick = GESTURES_ON.get() && now - t.since < 350.0 && t.moved < STILL * 2.0 && !t.held;
                    if quick && t.most == 2 {
                        set_gesture(Gesture::Undo);
                    } else if quick && t.most == 3 {
                        set_gesture(Gesture::Redo);
                    }
                    t.start.clear();
                }
            }
        }
    });
}

fn local_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

fn str_to_bytes(s: &str) -> Vec<u8> {
    s.chars().map(|c| c as u32 as u8).collect()
}

/// `window.gsStore` (index.html): files kept in IndexedDB.
fn gs_store() -> Option<JsValue> {
    let w = web_sys::window()?;
    js_sys::Reflect::get(&w, &"gsStore".into()).ok().filter(|v| v.is_object())
}

fn store_call(method: &str, args: &[JsValue]) -> Option<JsValue> {
    let store = gs_store()?;
    let f: js_sys::Function = js_sys::Reflect::get(&store, &method.into()).ok()?.dyn_into().ok()?;
    let a = js_sys::Array::new();
    for v in args {
        a.push(v);
    }
    f.apply(&store, &a).ok()
}

/// Put the kept files (settings, brush library, brush tips) back into the in-memory files,
/// and keep future changes.
async fn restore_settings() {
    if let Some(p) = store_call("loadAll", &[]).and_then(|p| p.dyn_into::<js_sys::Promise>().ok()) {
        if let Ok(list) = wasm_bindgen_futures::JsFuture::from(p).await {
            for pair in js_sys::Array::from(&list).iter() {
                let pair = js_sys::Array::from(&pair);
                let (Some(key), bytes) = (pair.get(0).as_string(), js_sys::Uint8Array::new(&pair.get(1))) else { continue };
                paint_core::fs::insert(&key, bytes.to_vec());
            }
        }
    }
    // files kept by earlier versions in localStorage move over
    if let Some(ls) = local_storage() {
        let keys: Vec<String> = (0..ls.length().unwrap_or(0)).filter_map(|i| ls.key(i).ok().flatten()).filter(|k| k.starts_with(STORE_PREFIX)).collect();
        for key in keys {
            if let Ok(Some(v)) = ls.get_item(&key) {
                let path = &key[STORE_PREFIX.len()..];
                let bytes = str_to_bytes(&v);
                store_call("put", &[path.into(), js_sys::Uint8Array::from(bytes.as_slice()).into()]);
                paint_core::fs::insert(path, bytes);
            }
            let _ = ls.remove_item(&key);
        }
    }
    paint_core::fs::set_persist_hook("/settings", |path, bytes| {
        let key: JsValue = path.display().to_string().into();
        match bytes {
            Some(b) => store_call("put", &[key, js_sys::Uint8Array::from(b).into()]),
            None => store_call("del", &[key]),
        };
    });
}

/// Everything kept in the browser (the settings folder: settings, brush library, tips) as one
/// `.gsbackup` file (a zip), offered as a download.
pub fn backup() -> Result<usize, String> {
    fn walk(dir: &Path, base: &Path, out: &mut Vec<(String, Vec<u8>)>) {
        let Ok(rd) = paint_core::fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            let p = e.path();
            if e.file_type().is_ok_and(|t| t.is_dir()) {
                walk(&p, base, out);
            } else if let (Ok(rel), Ok(bytes)) = (p.strip_prefix(base), paint_core::fs::read(&p)) {
                out.push((rel.to_string_lossy().replace('\\', "/"), bytes));
            }
        }
    }
    let base = Path::new("/settings");
    let mut files = Vec::new();
    walk(base, base, &mut files);
    if files.is_empty() {
        return Err("nothing to back up yet".into());
    }
    let d = js_sys::Date::new_0();
    let name = format!("Paintsane-backup-{}-{:02}-{:02}.gsbackup", d.get_full_year(), d.get_month() + 1, d.get_date());
    paint_formats::pack::write(&Path::new(paint_core::fs::DOWNLOADS).join(name), &files).map_err(|e| e.to_string())?;
    Ok(files.len())
}

/// Put a `.gsbackup` back: its files replace the kept ones, then the page reloads with them.
pub fn restore(path: &Path) -> Result<usize, String> {
    let files = paint_formats::pack::read(path).map_err(|e| e.to_string())?;
    let ok = |n: &str| !n.is_empty() && !n.starts_with('/') && !n.split(['/', '\\']).any(|c| c == "..");
    if files.is_empty() || !files.iter().all(|(n, _)| ok(n)) || !files.iter().any(|(n, _)| n == "settings.txt" || n.starts_with("library/")) {
        return Err("not a GrazySAI backup".into());
    }
    for (n, bytes) in &files {
        paint_core::fs::write(Path::new("/settings").join(n), bytes).map_err(|e| e.to_string())?;
    }
    // the browser storage writes finish first
    if let Some(w) = web_sys::window() {
        let reload = Closure::once_into_js(|| {
            if let Some(w) = web_sys::window() {
                let _ = w.location().reload();
            }
        });
        let _ = w.set_timeout_with_callback_and_timeout_and_arguments_0(reload.unchecked_ref(), 1500);
    }
    Ok(files.len())
}

fn prop_f64(obj: &JsValue, name: &str) -> Option<f64> {
    js_sys::Reflect::get(obj, &JsValue::from_str(name)).ok()?.as_f64()
}

fn prop_str(obj: &JsValue, name: &str) -> Option<String> {
    js_sys::Reflect::get(obj, &JsValue::from_str(name)).ok()?.as_string()
}

/// The Apple Pencil (or another stylus) touches the screen right now.
pub fn stylus_down() -> bool {
    STYLUS_DOWN.with(|s| !s.borrow().is_empty()) || PEN_POINTER_DOWN.get()
}

/// Fingers on the screen right now (QuickShape's second finger).
pub fn fingers_down() -> usize {
    let palms = PALMS.with(|p| p.borrow().clone());
    FINGERS_DOWN.with(|f| f.borrow().iter().filter(|id| !palms.contains(id)).count())
}

/// Apple Pencil: pressure and tilt go into the pen feed (as a tablet's do on the desktop);
/// fingers and the Pencil are told apart for `finger_pans`. Listens before eframe does and
/// changes nothing in the events.
fn install_pencil(feed: pen::PenFeed) {
    let Some(window) = web_sys::window() else { return };
    let handler = Closure::<dyn FnMut(web_sys::TouchEvent)>::new(move |e: web_sys::TouchEvent| {
        let kind = e.type_();
        let ending = matches!(kind.as_str(), "touchend" | "touchcancel");
        let changed = e.changed_touches();
        // Palm rejection, once the Pencil has been used: a touch that lands while the Pencil
        // draws (QuickShape's second finger), within half a second of it lifting, or that is
        // as large as a resting hand never reaches egui — it neither draws nor moves the canvas.
        let pencil_down = STYLUS_DOWN.with(|s| !s.borrow().is_empty()) || PEN_POINTER_DOWN.get();
        let just_lifted = PENCIL_UP.get().is_some_and(|t| t.elapsed().as_millis() < 500);
        let mut all_blocked = changed.length() > 0;
        for i in 0..changed.length() {
            let Some(t) = changed.get(i) else { continue };
            if prop_str(t.as_ref(), "touchType").as_deref() == Some("stylus") {
                all_blocked = false;
                continue;
            }
            let id = t.identifier();
            if kind == "touchstart" && STYLUS_SEEN.get() {
                let big = t.radius_x().max(t.radius_y()) > PALM_RADIUS;
                if big {
                    PALMS.with(|p| p.borrow_mut().insert(id));
                }
                if big || pencil_down || just_lifted {
                    BLOCKED.with(|b| b.borrow_mut().insert(id));
                }
            }
            if !BLOCKED.with(|b| b.borrow().contains(&id)) {
                all_blocked = false;
            }
            if ending {
                BLOCKED.with(|b| b.borrow_mut().remove(&id));
                PALMS.with(|p| p.borrow_mut().remove(&id));
            }
        }
        if all_blocked {
            e.stop_immediate_propagation();
        }
        for i in 0..changed.length() {
            let Some(t) = changed.get(i) else { continue };
            let id = t.identifier();
            let js: &JsValue = t.as_ref();
            let stylus = prop_str(js, "touchType").as_deref() == Some("stylus");
            if ending {
                if stylus {
                    PENCIL_UP.set(Some(web_time::Instant::now()));
                }
                STYLUS_DOWN.with(|s| s.borrow_mut().remove(&id));
                FINGERS_DOWN.with(|f| f.borrow_mut().remove(&id));
                continue;
            }
            if !stylus {
                FINGERS_DOWN.with(|f| f.borrow_mut().insert(id));
                continue;
            }
            STYLUS_SEEN.set(true);
            STYLUS_DOWN.with(|s| s.borrow_mut().insert(id));
            let force = t.force() as f32;
            // altitude: π/2 = upright; tilt 0..1 reaches 1 at 60° from upright (as the desktop pens)
            let tilt = prop_f64(js, "altitudeAngle").map_or(0.0, |a| ((std::f64::consts::FRAC_PI_2 - a).to_degrees() / 60.0).clamp(0.0, 1.0) as f32);
            let heading = prop_f64(js, "azimuthAngle").unwrap_or(0.0) as f32;
            if let Ok(mut s) = feed.lock() {
                if force > 0.0 {
                    TOUCH_FORCE.set(true);
                    s.pressure = force.clamp(0.0, 1.0);
                }
                s.eraser = false;
                s.tilt = tilt;
                s.tilt_heading = heading;
                s.rotation = 0.0;
                s.api = "Apple Pencil";
                s.at = Some(web_time::Instant::now());
                if s.device.is_empty() {
                    s.device = "Apple Pencil".to_string();
                    s.info = "pen: Apple Pencil (pressure, tilt)".to_string();
                }
            }
        }
        track_fingers(&kind, &e);
    });
    let opts = web_sys::AddEventListenerOptions::new();
    opts.set_capture(true);
    opts.set_passive(true);
    for kind in ["touchstart", "touchmove", "touchend", "touchcancel"] {
        let _ = window.add_event_listener_with_callback_and_add_event_listener_options(kind, handler.as_ref().unchecked_ref(), &opts);
    }
    handler.forget();
}

/// Language of the browser (`navigator.language`, e.g. `en-US` → `en`).
fn browser_lang() -> Option<String> {
    let lang = web_sys::window()?.navigator().language()?;
    Some(lang.split(['-', '_']).next()?.to_ascii_lowercase())
}

/// Offer `bytes` to the user as a file named after `path`.
/// `window.PaintsaneAndroid`: present when the program runs inside the Android app.
pub(crate) fn android() -> Option<JsValue> {
    let w = web_sys::window()?;
    js_sys::Reflect::get(&w, &"PaintsaneAndroid".into()).ok().filter(|v| v.is_object())
}

/// Call `PaintsaneAndroid.<method>(args…)`; false outside the Android app.
pub(crate) fn android_call(method: &str, args: &[JsValue]) -> bool {
    let Some(app) = android() else { return false };
    let Some(f) = js_sys::Reflect::get(&app, &method.into()).ok().and_then(|f| f.dyn_into::<js_sys::Function>().ok()) else { return false };
    let a = js_sys::Array::new();
    for v in args {
        a.push(v);
    }
    f.apply(&app, &a).is_ok()
}

fn base64(bytes: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for c in bytes.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if c.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if c.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    out
}

pub(crate) fn download(path: &Path, bytes: &[u8]) {
    let name = path.file_name().map_or_else(|| "picture".to_string(), |n| n.to_string_lossy().into_owned());
    // the Android app saves into Downloads/Paintsane itself (a WebView has no downloads)
    if android_call("save", &[name.as_str().into(), base64(bytes).into()]) {
        return;
    }
    let result = (|| -> Option<()> {
        let window = web_sys::window()?;
        let document = window.document()?;
        let array = js_sys::Uint8Array::from(bytes);
        let parts = js_sys::Array::of1(&array);
        let options = web_sys::BlobPropertyBag::new();
        options.set_type("application/octet-stream");
        let blob = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &options).ok()?;
        let url = web_sys::Url::create_object_url_with_blob(&blob).ok()?;
        let a: web_sys::HtmlAnchorElement = document.create_element("a").ok()?.dyn_into().ok()?;
        a.set_href(&url);
        a.set_download(&name);
        a.style().set_property("display", "none").ok()?;
        document.body()?.append_child(&a).ok()?;
        a.click();
        a.remove();
        // the browser has the file once the click is handled; free it a little later
        let revoke = wasm_bindgen::closure::Closure::once_into_js(move || {
            let _ = web_sys::Url::revoke_object_url(&url);
        });
        window.set_timeout_with_callback_and_timeout_and_arguments_0(revoke.unchecked_ref(), 60_000).ok()?;
        Some(())
    })();
    if result.is_none() {
        web_sys::console::error_1(&format!("could not offer {name} for download").into());
    }
}

/// A worker of the browser's thread pool (the build with threads): after the worker has
/// set up the module on the page's memory it calls this, which takes jobs until the page
/// closes (`paint_core::par`).
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn paintsane_worker() {
    #[cfg(target_feature = "atomics")]
    paint_core::par::worker_loop();
}

/// A measure from the console (`wasmBindings.paintsane_bench(1000, "Oil")`): one stroke of
/// a preset brush across a 2048 px canvas of colour bands, as `paint-brush/tests/
/// bench_brushes.rs` does; milliseconds.
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn paintsane_bench(size: f32, name: &str) -> f64 {
    let n = 2048u32;
    let mut doc = paint_core::Document::new(n, n);
    for y in 0..n as i32 {
        for x in 0..n as i32 {
            let (fx, fy) = (x as f32 / n as f32, y as f32 / n as f32);
            let c = [0.5 + 0.4 * (fx * 7.0).sin(), 0.5 + 0.4 * (fy * 5.0).cos(), 0.5 + 0.3 * ((fx + fy) * 4.0).sin(), 1.0];
            doc.layers[0].pixels.set(x, y, paint_core::pixel::from_f32(c));
        }
    }
    let Some(mut b) = (0..paint_brush::sai2_tool::PRESET_GROUPS.len()).flat_map(paint_brush::sai2_tool::preset_group).map(|(_, b)| b).find(|b| b.custom.as_deref() == Some(name)) else { return -1.0 };
    b.params.size = size;
    let mut live = paint_core::LiveStroke::new(vec![0], b.stroke(None), [200, 60, 40]);
    let now = || js_sys::Date::now();
    let t0 = now();
    let pts = 240;
    for i in 0..pts {
        let t = i as f32 / (pts - 1) as f32;
        let p = paint_core::InputPoint { x: n as f32 * (0.15 + 0.7 * t), y: n as f32 * (0.5 + 0.25 * (t * std::f32::consts::TAU).sin()), pressure: 0.4 + 0.6 * (t * 3.14).sin() };
        live.stroke.add_point(p);
        if i % 4 == 3 {
            doc.live_update(&mut live);
        }
    }
    doc.live_finish(live);
    now() - t0
}

/// The build with threads: web workers on the same memory and module, one fewer than the
/// device's cores (the page's own thread waits while they work), at most 8.
#[cfg(target_feature = "atomics")]
fn start_workers() {
    const SCRIPT: &str = r#"(function (module, memory) {
  const glue = window.__psGlue;
  if (!glue || !self.crossOriginIsolated) return Promise.resolve(0);
  const n = Math.max(1, Math.min(8, (navigator.hardwareConcurrency || 4) - 1));
  const code = "self.onmessage = async (e) => { const m = await import(e.data.glue);" +
    " await m.default({ module_or_path: e.data.module, memory: e.data.memory });" +
    " postMessage('ready'); m.paintsane_worker(); };";
  const url = URL.createObjectURL(new Blob([code], { type: 'text/javascript' }));
  window.__psWorkers = [];
  return new Promise((resolve) => {
    let ready = 0;
    for (let i = 0; i < n; i++) {
      const w = new Worker(url, { type: 'module', name: 'paintsane-' + i });
      w.onmessage = () => { if (++ready === n) resolve(n); };
      w.onerror = (e) => { console.warn('worker failed', e.message); resolve(0); };
      w.postMessage({ glue, module, memory });
      window.__psWorkers.push(w);
    }
  });
})"#;
    wasm_bindgen_futures::spawn_local(async {
        let Ok(f) = js_sys::eval(SCRIPT).and_then(|f| f.dyn_into::<js_sys::Function>().map_err(|e| e.into())) else { return };
        let Ok(p) = f.call2(&JsValue::NULL, &wasm_bindgen::module(), &wasm_bindgen::memory()) else { return };
        if let Ok(n) = wasm_bindgen_futures::JsFuture::from(js_sys::Promise::from(p)).await {
            let n = n.as_f64().unwrap_or(0.0) as usize;
            paint_core::par::set_workers(n);
            web_sys::console::log_1(&format!("Paintsane: {n} worker threads").into());
        }
    });
}

pub fn start() {
    // a worker of the thread pool sets up the module too: the app runs on the page only
    if js_sys::global().dyn_into::<web_sys::Window>().is_err() {
        return;
    }
    console_error_panic_hook::set_once();
    #[cfg(target_feature = "atomics")]
    start_workers();
    paint_core::fs::set_download_hook(download);

    wasm_bindgen_futures::spawn_local(async {
        restore_settings().await;
        let lang = crate::settings::Settings::load()
            .str("lang")
            .map(str::to_string)
            .or_else(browser_lang)
            .unwrap_or_else(|| "en".to_string());
        i18n::set(&lang);
        let Some(canvas) = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.get_element_by_id("grazysai_canvas"))
            .and_then(|e| e.dyn_into::<web_sys::HtmlCanvasElement>().ok())
        else {
            web_sys::console::error_1(&"no <canvas id=\"grazysai_canvas\"> in the page".into());
            return;
        };
        let options = eframe::WebOptions::default();
        let started = eframe::WebRunner::new()
            .start(
                canvas,
                options,
                Box::new(|cc| {
                    i18n::install_fonts(&cc.egui_ctx);
                    let feed = pen::new_feed();
                    let app = PaintApp::new(None, feed.clone());
                    pen::spawn(feed.clone(), cc.egui_ctx.clone());
                    install_pencil(feed.clone());
                    install_hover(feed);
                    CTX.with(|c| *c.borrow_mut() = Some(cc.egui_ctx.clone()));
                    sai_ui::apply_style(&cc.egui_ctx);
                    Ok(Box::new(app))
                }),
            )
            .await;
        let loading = web_sys::window().and_then(|w| w.document()).and_then(|d| d.get_element_by_id("loading"));
        match started {
            Ok(()) => {
                if let Some(el) = loading {
                    el.remove();
                }
            }
            Err(e) => {
                if let Some(el) = loading {
                    el.set_text_content(Some("Paintsane could not start in this browser. See the console for details."));
                }
                web_sys::console::error_2(&"Paintsane failed to start:".into(), &e);
            }
        }
    });
}

/// The app's egui context, once the app has started.
pub(crate) fn ctx() -> Option<eframe::egui::Context> {
    CTX.with(|c| c.borrow().clone())
}

/// Video in the browser (also Safari on the iPad): the browser's own H.264 encoder
/// (WebCodecs) codes the frames, with exact times however long each took to draw; the
/// samples are put into an MP4 by `paint_formats::mp4`. No ffmpeg.
pub(crate) mod video {
    use wasm_bindgen::JsCast;
    use wasm_bindgen::JsValue;

    const SCRIPT: &str = r#"
window.__psVideo = window.__psVideo || {
  state: 'idle', err: '', chunks: [], keys: [], desc: null, enc: null, canvas: null,
  async start(w, h, fps) {
    this.state = 'config'; this.err = ''; this.chunks = []; this.keys = []; this.desc = null;
    if (!('VideoEncoder' in window) || !('VideoFrame' in window)) { this.state = 'error'; this.err = 'no VideoEncoder'; return; }
    this.canvas = document.createElement('canvas'); this.canvas.width = w; this.canvas.height = h;
    const codecs = ['avc1.640034', 'avc1.640033', 'avc1.64002a', 'avc1.640028', 'avc1.4d0028', 'avc1.42e01f'];
    for (const codec of codecs) {
      const cfg = { codec, width: w, height: h, bitrate: Math.max(1e6, Math.min(25e6, w * h * fps * 0.2)), framerate: fps, avc: { format: 'avc' } };
      try {
        const s = await VideoEncoder.isConfigSupported(cfg);
        if (!s.supported) continue;
        this.enc = new VideoEncoder({
          output: (chunk, meta) => {
            const b = new Uint8Array(chunk.byteLength); chunk.copyTo(b);
            this.chunks.push(b); this.keys.push(chunk.type === 'key');
            const d = meta && meta.decoderConfig && meta.decoderConfig.description;
            if (d && !this.desc) this.desc = new Uint8Array(ArrayBuffer.isView(d) ? d.buffer.slice(d.byteOffset, d.byteOffset + d.byteLength) : d.slice(0));
          },
          error: (e) => { this.state = 'error'; this.err = String(e); },
        });
        this.enc.configure(cfg);
        this.state = 'ready';
        return;
      } catch (e) { this.err = String(e); }
    }
    this.state = 'error'; if (!this.err) this.err = 'H.264 not supported';
  },
  frame(rgba, w, h, i, fps, key) {
    const ctx = this.canvas.getContext('2d');
    ctx.putImageData(new ImageData(new Uint8ClampedArray(rgba.buffer, rgba.byteOffset, rgba.byteLength), w, h), 0, 0);
    const f = new VideoFrame(this.canvas, { timestamp: Math.round(i * 1e6 / fps), duration: Math.round(1e6 / fps) });
    this.enc.encode(f, { keyFrame: key }); f.close();
  },
  queue() { return this.enc ? this.enc.encodeQueueSize : 0; },
  async finish() {
    this.state = 'flush';
    try { await this.enc.flush(); this.enc.close(); this.enc = null; this.canvas = null; this.state = 'done'; }
    catch (e) { this.state = 'error'; this.err = String(e); }
  },
};
true
"#;

    fn obj() -> Option<JsValue> {
        let w = web_sys::window()?;
        let o = js_sys::Reflect::get(&w, &"__psVideo".into()).ok().filter(|o| o.is_object());
        if o.is_some() {
            return o;
        }
        js_sys::eval(SCRIPT).ok()?;
        js_sys::Reflect::get(&w, &"__psVideo".into()).ok()
    }

    fn call(name: &str, args: &[JsValue]) -> Option<JsValue> {
        let o = obj()?;
        let f: js_sys::Function = js_sys::Reflect::get(&o, &name.into()).ok()?.dyn_into().ok()?;
        f.apply(&o, &args.iter().cloned().collect::<js_sys::Array>()).ok()
    }

    fn field(name: &str) -> Option<JsValue> {
        js_sys::Reflect::get(&obj()?, &name.into()).ok()
    }

    /// The browser can code H.264 video.
    pub fn supported() -> bool {
        js_sys::eval("'VideoEncoder' in window && 'VideoFrame' in window").ok().and_then(|v| v.as_bool()).unwrap_or(false)
    }

    pub fn start(w: u32, h: u32, fps: u32) {
        call("start", &[w.into(), h.into(), fps.into()]);
    }

    /// `idle`, `config`, `ready`, `flush`, `done` or `error` (and the error).
    pub fn state() -> (String, String) {
        (field("state").and_then(|v| v.as_string()).unwrap_or_default(), field("err").and_then(|v| v.as_string()).unwrap_or_default())
    }

    pub fn frame(rgba: &[u8], w: u32, h: u32, i: u32, fps: u32, key: bool) {
        call("frame", &[js_sys::Uint8Array::from(rgba).into(), w.into(), h.into(), i.into(), fps.into(), key.into()]);
    }

    /// Frames waiting to be coded.
    pub fn queue() -> u32 {
        call("queue", &[]).and_then(|v| v.as_f64()).unwrap_or(0.0) as u32
    }

    pub fn finish() {
        call("finish", &[]);
    }

    /// The coded samples, which of them are key frames, and the decoder configuration (avcC).
    pub fn take() -> (Vec<Vec<u8>>, Vec<bool>, Vec<u8>) {
        let chunks: js_sys::Array = field("chunks").and_then(|v| v.dyn_into().ok()).unwrap_or_default();
        let keys: js_sys::Array = field("keys").and_then(|v| v.dyn_into().ok()).unwrap_or_default();
        let samples = chunks.iter().map(|c| js_sys::Uint8Array::new(&c).to_vec()).collect();
        let keys = keys.iter().map(|k| k.as_bool().unwrap_or(false)).collect();
        let desc = field("desc").filter(|d| !d.is_null() && !d.is_undefined()).map(|d| js_sys::Uint8Array::new(&d).to_vec()).unwrap_or_default();
        if let Some(o) = obj() {
            let _ = js_sys::Reflect::set(&o, &"chunks".into(), &js_sys::Array::new());
            let _ = js_sys::Reflect::set(&o, &"state".into(), &"idle".into());
        }
        (samples, keys, desc)
    }
}

/// The sound track in the browser: WebAudio decodes and plays it, and WebCodecs codes it
/// as AAC for the video.
pub(crate) mod audio {
    use wasm_bindgen::JsCast;
    use wasm_bindgen::JsValue;

    const SCRIPT: &str = r#"
window.__psAudio = window.__psAudio || {
  state: 'idle', err: '', buf: null, ctx: null, src: null, peaks: null, aac: [], desc: null, rate: 0, channels: 0,
  context() { if (!this.ctx) this.ctx = new (window.AudioContext || window.webkitAudioContext)(); return this.ctx; },
  async load(bytes) {
    this.state = 'loading'; this.err = '';
    try {
      const ctx = this.context();
      const ab = bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength);
      this.buf = await new Promise((ok, no) => { const p = ctx.decodeAudioData(ab, ok, no); if (p && p.then) p.then(ok, no); });
      const n = this.buf.length, ch = this.buf.numberOfChannels, per = Math.max(1, Math.floor(this.buf.sampleRate / 100));
      const peaks = new Float32Array(Math.ceil(n / per));
      for (let c = 0; c < ch; c++) {
        const d = this.buf.getChannelData(c);
        for (let i = 0; i < n; i++) { const v = Math.abs(d[i]); const k = (i / per) | 0; if (v > peaks[k]) peaks[k] = v; }
      }
      let top = 0; for (const v of peaks) top = Math.max(top, v);
      if (top > 0) for (let i = 0; i < peaks.length; i++) peaks[i] /= top;
      this.peaks = peaks; this.state = 'ready';
    } catch (e) { this.state = 'error'; this.err = String(e); this.buf = null; }
  },
  stop() { if (this.src) { try { this.src.stop(); } catch (e) {} this.src = null; } },
  play(at, dur) {
    this.stop(); if (!this.buf) return;
    const ctx = this.context(); if (ctx.state === 'suspended') ctx.resume();
    if (at >= this.buf.duration) return;
    const s = ctx.createBufferSource(); s.buffer = this.buf; s.connect(ctx.destination);
    if (dur > 0) s.start(0, Math.max(0, at), dur); else s.start(0, Math.max(0, at));
    this.src = s;
  },
  clear() { this.stop(); this.buf = null; this.peaks = null; this.state = 'idle'; },
  async encode(from, dur) {
    this.state = 'coding'; this.aac = []; this.desc = null;
    try {
      if (!('AudioEncoder' in window) || !this.buf) throw 'no AudioEncoder';
      const rate = this.buf.sampleRate, ch = Math.min(2, this.buf.numberOfChannels);
      const cfg = { codec: 'mp4a.40.2', sampleRate: rate, numberOfChannels: ch, bitrate: 128000 };
      const s = await AudioEncoder.isConfigSupported(cfg);
      if (!s.supported) throw 'AAC not supported';
      const enc = new AudioEncoder({
        output: (chunk, meta) => {
          const b = new Uint8Array(chunk.byteLength); chunk.copyTo(b); this.aac.push(b);
          const d = meta && meta.decoderConfig && meta.decoderConfig.description;
          if (d && !this.desc) this.desc = new Uint8Array(ArrayBuffer.isView(d) ? d.buffer.slice(d.byteOffset, d.byteOffset + d.byteLength) : d.slice(0));
        },
        error: (e) => { this.state = 'error'; this.err = String(e); },
      });
      enc.configure(cfg);
      const a = Math.max(0, Math.floor(from * rate)), b = Math.min(this.buf.length, Math.floor((from + dur) * rate));
      const block = rate; // a second at a time
      for (let i = a; i < b; i += block) {
        const n = Math.min(block, b - i), data = new Float32Array(n * ch);
        for (let c = 0; c < ch; c++) data.set(this.buf.getChannelData(c).subarray(i, i + n), c * n);
        const ad = new AudioData({ format: 'f32-planar', sampleRate: rate, numberOfFrames: n, numberOfChannels: ch, timestamp: Math.round((i - a) * 1e6 / rate), data });
        enc.encode(ad); ad.close();
      }
      await enc.flush(); enc.close();
      this.rate = rate; this.channels = ch;
      this.state = this.desc ? 'coded' : 'error';
    } catch (e) { this.state = 'error'; this.err = String(e); }
  },
};
true
"#;

    fn obj() -> Option<JsValue> {
        let w = web_sys::window()?;
        let o = js_sys::Reflect::get(&w, &"__psAudio".into()).ok().filter(|o| o.is_object());
        if o.is_some() {
            return o;
        }
        js_sys::eval(SCRIPT).ok()?;
        js_sys::Reflect::get(&w, &"__psAudio".into()).ok()
    }

    fn call(name: &str, args: &[JsValue]) -> Option<JsValue> {
        let o = obj()?;
        let f: js_sys::Function = js_sys::Reflect::get(&o, &name.into()).ok()?.dyn_into().ok()?;
        f.apply(&o, &args.iter().cloned().collect::<js_sys::Array>()).ok()
    }

    fn field(name: &str) -> Option<JsValue> {
        js_sys::Reflect::get(&obj()?, &name.into()).ok()
    }

    pub fn load(bytes: &[u8]) {
        call("load", &[js_sys::Uint8Array::from(bytes).into()]);
    }

    /// `idle`, `loading`, `ready`, `coding`, `coded` or `error` (and the error).
    pub fn state() -> (String, String) {
        (field("state").and_then(|v| v.as_string()).unwrap_or_default(), field("err").and_then(|v| v.as_string()).unwrap_or_default())
    }

    /// Length in seconds and loudness 100 times a second.
    pub fn decoded() -> Option<(f32, Vec<f32>)> {
        let buf = field("buf").filter(|b| b.is_object())?;
        let seconds = js_sys::Reflect::get(&buf, &"duration".into()).ok()?.as_f64()? as f32;
        let peaks = js_sys::Float32Array::new(&field("peaks")?).to_vec();
        Some((seconds, peaks))
    }

    /// Play from `at` seconds, for `dur` seconds (0 — to the end).
    pub fn play(at: f32, dur: f32) {
        call("play", &[at.into(), dur.into()]);
    }

    pub fn stop() {
        call("stop", &[]);
    }

    pub fn clear() {
        call("clear", &[]);
    }

    /// Code `dur` seconds from `from` as AAC (then `state` is `coded`).
    pub fn encode(from: f32, dur: f32) {
        call("encode", &[from.into(), dur.into()]);
    }

    pub fn supports_aac() -> bool {
        js_sys::eval("'AudioEncoder' in window && 'AudioData' in window").ok().and_then(|v| v.as_bool()).unwrap_or(false)
    }

    /// The AAC frames, the decoder configuration, rate and channels.
    pub fn take_aac() -> (Vec<Vec<u8>>, Vec<u8>, u32, u16) {
        let chunks: js_sys::Array = field("aac").and_then(|v| v.dyn_into().ok()).unwrap_or_default();
        let frames = chunks.iter().map(|c| js_sys::Uint8Array::new(&c).to_vec()).collect();
        let desc = field("desc").filter(|d| d.is_object()).map(|d| js_sys::Uint8Array::new(&d).to_vec()).unwrap_or_default();
        let rate = field("rate").and_then(|v| v.as_f64()).unwrap_or(48000.0) as u32;
        let ch = field("channels").and_then(|v| v.as_f64()).unwrap_or(2.0) as u16;
        if let Some(o) = obj() {
            let _ = js_sys::Reflect::set(&o, &"aac".into(), &js_sys::Array::new());
            let _ = js_sys::Reflect::set(&o, &"state".into(), &"ready".into());
        }
        (frames, desc, rate, ch)
    }
}
