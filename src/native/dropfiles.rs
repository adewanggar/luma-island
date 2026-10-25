use std::{
    cell::Cell,
    time::{Duration, Instant},
};
use windows::{
    core::*,
    Win32::{
        Foundation::*,
        System::{Com::*, Ole::*, SystemServices::MODIFIERKEYS_FLAGS},
        UI::Shell::*,
    },
};
use windows_sys::Win32::System::Memory::*;
fn with_app<R>(f: impl FnOnce(&mut crate::App) -> R) -> Option<R> {
    crate::APP.with(|cell| {
        let mut guard = cell.try_borrow_mut().ok()?;
        guard.as_mut().map(f)
    })
}
fn offered_effect(allowed: DROPEFFECT) -> DROPEFFECT {
    if allowed.0 & DROPEFFECT_COPY.0 != 0 {
        DROPEFFECT_COPY
    } else if allowed.0 & DROPEFFECT_LINK.0 != 0 {
        DROPEFFECT_LINK
    } else {
        DROPEFFECT_NONE
    }
}
fn format() -> FORMATETC {
    FORMATETC {
        cfFormat: 15,
        ptd: std::ptr::null_mut(),
        dwAspect: DVASPECT_CONTENT.0,
        lindex: -1,
        tymed: TYMED_HGLOBAL.0 as u32,
    }
}
unsafe fn read(data: &IDataObject) -> Result<Vec<String>> {
    let mut medium = data.GetData(&format())?;
    let h = medium.u.hGlobal;
    let drop = HDROP(h.0);
    let count = DragQueryFileW(drop, u32::MAX, None);
    let mut out = Vec::new();
    for i in 0..count {
        let n = DragQueryFileW(drop, i, None);
        let mut buf = vec![0; n as usize + 1];
        DragQueryFileW(drop, i, Some(&mut buf));
        out.push(String::from_utf16_lossy(&buf[..n as usize]));
    }
    ReleaseStgMedium(&mut medium);
    Ok(out)
}
#[implement(IDropTarget)]
struct Target {
    accept: Cell<bool>,
}
impl IDropTarget_Impl for Target_Impl {
    fn DragEnter(
        &self,
        data: Option<&IDataObject>,
        _: MODIFIERKEYS_FLAGS,
        _: &POINTL,
        effect: *mut DROPEFFECT,
    ) -> Result<()> {
        unsafe {
            if effect.is_null() {
                return Err(Error::from_hresult(E_POINTER));
            }
            let offered = offered_effect(*effect);
            let supported = offered != DROPEFFECT_NONE
                && data.is_some_and(|d| d.QueryGetData(&format()).is_ok());
            let accepted = supported && with_app(|a| a.shelf_drag_enter()).unwrap_or(false);
            if self.accept.replace(accepted) && !accepted {
                with_app(|a| a.shelf_drag_end(false));
            }
            *effect = if accepted { offered } else { DROPEFFECT_NONE };
        }
        Ok(())
    }
    fn DragOver(&self, _: MODIFIERKEYS_FLAGS, _: &POINTL, effect: *mut DROPEFFECT) -> Result<()> {
        unsafe {
            if effect.is_null() {
                return Err(Error::from_hresult(E_POINTER));
            }
            let offered = offered_effect(*effect);
            let accepted = self.accept.get()
                && offered != DROPEFFECT_NONE
                && with_app(|a| a.shelf_drag_enter()).unwrap_or(false);
            if !accepted && self.accept.replace(false) {
                with_app(|a| a.shelf_drag_end(false));
            }
            *effect = if accepted { offered } else { DROPEFFECT_NONE };
        }
        Ok(())
    }
    fn DragLeave(&self) -> Result<()> {
        if self.accept.replace(false) {
            unsafe {
                with_app(|a| a.shelf_drag_end(false));
            }
        }
        Ok(())
    }
    fn Drop(
        &self,
        data: Option<&IDataObject>,
        _: MODIFIERKEYS_FLAGS,
        pt: &POINTL,
        effect: *mut DROPEFFECT,
    ) -> Result<()> {
        unsafe {
            if effect.is_null() {
                return Err(Error::from_hresult(E_POINTER));
            }
            let offered = offered_effect(*effect);
            let files = if self.accept.replace(false) && offered != DROPEFFECT_NONE {
                data.and_then(|d| read(d).ok())
            } else {
                None
            };
            let accepted = files.is_some_and(|files| {
                with_app(|a| {
                    let mut point = windows_sys::Win32::Foundation::POINT { x: pt.x, y: pt.y };
                    windows_sys::Win32::Graphics::Gdi::ScreenToClient(a.hwnd, &mut point);
                    a.shelf_drop(files, (point.x as f32 / a.scale, point.y as f32 / a.scale))
                })
                .unwrap_or(false)
            });
            if !accepted {
                with_app(|a| a.shelf_drag_end(false));
            }
            *effect = if accepted { offered } else { DROPEFFECT_NONE };
        }
        Ok(())
    }
}
pub unsafe fn register(hwnd: windows_sys::Win32::Foundation::HWND) -> Option<IDropTarget> {
    let target: IDropTarget = Target {
        accept: Cell::new(false),
    }
    .into();
    if RegisterDragDrop(HWND(hwnd), &target).is_ok() {
        Some(target)
    } else {
        None
    }
}
#[implement(IDropSource)]
struct Source;
impl IDropSource_Impl for Source_Impl {
    fn QueryContinueDrag(&self, escape: BOOL, keys: MODIFIERKEYS_FLAGS) -> HRESULT {
        if escape.as_bool() {
            DRAGDROP_S_CANCEL
        } else if keys.0 & 1 == 0 {
            DRAGDROP_S_DROP
        } else {
            S_OK
        }
    }
    fn GiveFeedback(&self, _: DROPEFFECT) -> HRESULT {
        DRAGDROP_S_USEDEFAULTCURSORS
    }
}
#[implement(IDataObject)]
struct FileData {
    paths: Vec<String>,
}
impl IDataObject_Impl for FileData_Impl {
    fn GetData(&self, input: *const FORMATETC) -> Result<STGMEDIUM> {
        unsafe {
            if input.is_null()
                || (*input).cfFormat != 15
                || (*input).tymed & TYMED_HGLOBAL.0 as u32 == 0
            {
                return Err(Error::from_hresult(DV_E_FORMATETC));
            }
            let mut names = self
                .paths
                .iter()
                .flat_map(|p| p.encode_utf16().chain(std::iter::once(0)))
                .collect::<Vec<_>>();
            names.push(0);
            let size = std::mem::size_of::<DROPFILES>() + (names.len() + 1) * 2;
            let handle = GlobalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, size);
            if handle.is_null() {
                return Err(Error::from_win32());
            }
            let ptr = GlobalLock(handle);
            if ptr.is_null() {
                let _ = GlobalFree(HGLOBAL(handle));
                return Err(Error::from_win32());
            }
            let header = ptr as *mut DROPFILES;
            (*header).pFiles = std::mem::size_of::<DROPFILES>() as u32;
            (*header).fWide = BOOL(1);
            std::ptr::copy_nonoverlapping(
                names.as_ptr(),
                (ptr as *mut u8)
                    .add(std::mem::size_of::<DROPFILES>())
                    .cast::<u16>(),
                names.len(),
            );
            GlobalUnlock(handle);
            Ok(STGMEDIUM {
                tymed: TYMED_HGLOBAL.0 as u32,
                u: STGMEDIUM_0 {
                    hGlobal: HGLOBAL(handle),
                },
                pUnkForRelease: std::mem::ManuallyDrop::new(None),
            })
        }
    }
    fn GetDataHere(&self, _: *const FORMATETC, _: *mut STGMEDIUM) -> Result<()> {
        Err(Error::from_hresult(E_NOTIMPL))
    }
    fn QueryGetData(&self, f: *const FORMATETC) -> HRESULT {
        unsafe {
            if !f.is_null() && (*f).cfFormat == 15 && (*f).tymed & TYMED_HGLOBAL.0 as u32 != 0 {
                S_OK
            } else {
                DV_E_FORMATETC
            }
        }
    }
    fn GetCanonicalFormatEtc(&self, _: *const FORMATETC, out: *mut FORMATETC) -> HRESULT {
        unsafe {
            if !out.is_null() {
                (*out).ptd = std::ptr::null_mut();
            }
        }
        E_NOTIMPL
    }
    fn SetData(&self, _: *const FORMATETC, _: *const STGMEDIUM, _: BOOL) -> Result<()> {
        Err(Error::from_hresult(E_NOTIMPL))
    }
    fn EnumFormatEtc(&self, direction: u32) -> Result<IEnumFORMATETC> {
        if direction == DATADIR_GET.0 as u32 {
            unsafe { SHCreateStdEnumFmtEtc(&[format()]) }
        } else {
            Err(Error::from_hresult(E_NOTIMPL))
        }
    }
    fn DAdvise(&self, _: *const FORMATETC, _: u32, _: Option<&IAdviseSink>) -> Result<u32> {
        Err(Error::from_hresult(OLE_E_ADVISENOTSUPPORTED))
    }
    fn DUnadvise(&self, _: u32) -> Result<()> {
        Err(Error::from_hresult(OLE_E_ADVISENOTSUPPORTED))
    }
    fn EnumDAdvise(&self) -> Result<IEnumSTATDATA> {
        Err(Error::from_hresult(OLE_E_ADVISENOTSUPPORTED))
    }
}
pub unsafe fn drag_file(path: &str) {
    let data: IDataObject = FileData {
        paths: vec![path.into()],
    }
    .into();
    let source: IDropSource = Source.into();
    let mut effect = DROPEFFECT_NONE;
    let _ = DoDragDrop(
        &data,
        &source,
        DROPEFFECT_COPY | DROPEFFECT_LINK,
        &mut effect,
    );
}

pub const RIPPLE_SECONDS: f32 = 0.6;
pub struct Ripple {
    pub started: Instant,
    pub x: f32,
    pub y: f32,
}
impl Ripple {
    pub fn active(&self) -> bool {
        self.started.elapsed().as_secs_f32() < RIPPLE_SECONDS
    }
    pub fn waves(elapsed: f32) -> [(f32, u8); 2] {
        let t = if elapsed.is_finite() {
            elapsed.max(0.)
        } else {
            RIPPLE_SECONDS
        };
        std::array::from_fn(|i| {
            let phase = (t - i as f32 * 0.08) / (RIPPLE_SECONDS - i as f32 * 0.08);
            if !(0.0..1.0).contains(&phase) {
                return (0., 0);
            }
            let ease = 1. - (1. - phase).powi(3);
            (5. + 98. * ease, (68. * (1. - phase).powi(2)) as u8)
        })
    }
}
impl crate::App {
    pub fn can_shelf_drag(&self) -> bool {
        self.state.pages[3]
            && !self.session_locked
            && !self.fullscreen
            && self.settings.is_none()
            && self.launcher.is_none()
            && self.dialog.is_null()
            && !self.capture.busy
            && !self.capture.selecting
            && !self.capture.recording()
            && !self.overview.editing()
            && !self.widgets.editing()
            && self.mixer.drag.is_none()
            && self.water_editor.is_none()
            && self.todo_editor.is_none()
    }
    pub unsafe fn shelf_drag_enter(&mut self) -> bool {
        if !self.can_shelf_drag() {
            return false;
        }
        self.closing = None;
        if !self.shelf_drag_active {
            self.shelf_drag_active = true;
            self.shelf_ripple = None;
            self.lyrics = false;
            self.transition = None;
            self.queued = None;
            self.peek = None;
            let already_open =
                self.page == 3 && self.expanded && !self.open_anim.is_some_and(|m| m.closing);
            self.page = 3;
            if !already_open {
                self.expanded = false;
                self.open();
            } else {
                self.draw();
            }
        }
        true
    }
    pub unsafe fn shelf_drag_end(&mut self, hovered: bool) {
        if !self.shelf_drag_active {
            return;
        }
        self.shelf_drag_active = false;
        self.hover = hovered;
        self.mouse_down = None;
        self.set_button_hover(None);
        self.closing = if hovered { None } else { Some(Instant::now()) };
        if !self.synthetic_input {
            use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
            let mut track = TRACKMOUSEEVENT {
                cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: if hovered {
                    TME_LEAVE
                } else {
                    TME_CANCEL | TME_LEAVE
                },
                hwndTrack: self.hwnd,
                dwHoverTime: 0,
            };
            TrackMouseEvent(&mut track);
        }
        self.animate();
        self.draw();
    }
    pub unsafe fn shelf_drop(&mut self, files: Vec<String>, point: (f32, f32)) -> bool {
        if !self.can_shelf_drag() {
            return false;
        }
        let files = files
            .into_iter()
            .filter(|p| std::path::Path::new(p).exists())
            .collect::<Vec<_>>();
        if files.is_empty() {
            self.shelf_drag_end(false);
            return false;
        }
        if !self.shelf_drag_enter() {
            return false;
        }
        self.add_files(files);
        // Store the actual logical client point, independent of the current morph width.
        self.shelf_ripple = Some(Ripple {
            started: Instant::now(),
            x: if point.0.is_finite() {
                point.0.clamp(0., 640.)
            } else {
                320.
            },
            y: if point.1.is_finite() {
                point.1.clamp(0., crate::ui::OPEN_HEIGHT)
            } else {
                70.
            },
        });
        self.shelf_drag_end(true);
        true
    }
    pub fn shelf_ripple_visible(&self) -> bool {
        self.shelf_ripple.as_ref().is_some_and(Ripple::active)
            && self.expanded
            && self.page == 3
            && self.peek.is_none()
            && self.settings.is_none()
            && self.launcher.is_none()
            && !self.session_locked
            && !self.fullscreen
    }
}
pub unsafe fn draw_ripple(a: &crate::App, r: &mut crate::graphics::Renderer) {
    if !a.shelf_ripple_visible() {
        return;
    }
    let ripple = a.shelf_ripple.as_ref().unwrap();
    let (ox, oy) = (r.ox, r.oy);
    r.ox = 0.;
    r.oy = 0.;
    let saved = r.save();
    let h = a.window_height;
    let radius = h.min(28.) / 2. + ((h - 60.) / 104.).clamp(0., 1.) * 18.;
    r.clip_notch((640. - a.window_width) / 2., a.window_width, h, radius);
    for (radius, alpha) in Ripple::waves(ripple.started.elapsed().as_secs_f32()) {
        if alpha > 0 {
            r.circle_outline(
                ripple.x,
                ripple.y,
                radius,
                (alpha as u32) << 24 | 0x00c7fff2,
                1.4,
            );
        }
    }
    r.restore(saved);
    r.ox = ox;
    r.oy = oy;
}

/// Owned native fixtures call the registered COM interface, without moving the user's cursor.
pub unsafe fn integration_check(
    target: &IDropTarget,
    hwnd: windows_sys::Win32::Foundation::HWND,
) -> std::result::Result<Vec<String>, String> {
    let root = with_app(|a| a.store.root.clone()).ok_or("Missing owned App")?;
    let fixture = root.join("drag-fixtures");
    std::fs::create_dir_all(fixture.join("Folder")).map_err(|e| e.to_string())?;
    std::fs::write(fixture.join("Catatan é.txt"), "Owned drag-and-drop fixture")
        .map_err(|e| e.to_string())?;
    let paths = vec![fixture.join("Catatan é.txt"), fixture.join("Folder")]
        .into_iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    let data: IDataObject = FileData {
        paths: paths.clone(),
    }
    .into();
    assert_eq!(read(&data).map_err(|e| e.to_string())?, paths);
    with_app(|a| {
        a.state.pages[3] = true;
        a.state.mascot = false;
        a.browser_active = true;
        a.expanded = false;
        a.peek = None;
        a.open_anim = None;
        a.media.playing = false;
        a.draw();
    })
    .ok_or("Owned App unavailable")?;
    let mut client = windows_sys::Win32::Foundation::POINT {
        x: (320. * with_app(|a| a.scale).unwrap()) as i32,
        y: 2,
    };
    windows_sys::Win32::Graphics::Gdi::ClientToScreen(hwnd, &mut client);
    let point = POINTL {
        x: client.x,
        y: client.y,
    };
    let mut effect = DROPEFFECT_COPY | DROPEFFECT_MOVE;
    target
        .DragEnter(&data, MODIFIERKEYS_FLAGS(1), point, &mut effect)
        .map_err(|e| e.to_string())?;
    assert_eq!(effect, DROPEFFECT_COPY);
    let started = with_app(|a| {
        assert!(a.shelf_drag_active && a.expanded && a.page == 3 && a.peek.is_none());
        let motion = a.open_anim.unwrap();
        assert_eq!(motion.from, (112., 5.));
        assert_eq!(motion.to, (420., 164.));
        motion.start
    })
    .unwrap();
    for _ in 0..20 {
        effect = DROPEFFECT_COPY;
        target
            .DragOver(MODIFIERKEYS_FLAGS(1), point, &mut effect)
            .map_err(|e| e.to_string())?;
        assert_eq!(effect, DROPEFFECT_COPY);
        with_app(|a| assert_eq!(a.open_anim.unwrap().start, started)).unwrap();
    }
    with_app(|a| {
        a.hover = false;
        a.closing = Some(Instant::now() - Duration::from_secs(1));
        a.open_anim.as_mut().unwrap().start = Instant::now() - Duration::from_secs(1);
        a.animation_tick();
        assert!(a.closing.is_none() && a.expanded && a.open_anim.is_none());
        assert!(!a.frame_clock.active());
    })
    .unwrap();
    let mut results = vec!["PASS native CF_HDROP drag enter opens File Shelf from the browser line; repeated DragOver preserves its morph and holds it open without an idle frame loop".into()];
    let scale = with_app(|a| a.scale).unwrap();
    let mut release = windows_sys::Win32::Foundation::POINT {
        x: (365. * scale).round() as i32,
        y: (85. * scale).round() as i32,
    };
    windows_sys::Win32::Graphics::Gdi::ClientToScreen(hwnd, &mut release);
    effect = DROPEFFECT_COPY;
    target
        .Drop(
            &data,
            MODIFIERKEYS_FLAGS(0),
            POINTL {
                x: release.x,
                y: release.y,
            },
            &mut effect,
        )
        .map_err(|e| e.to_string())?;
    assert_eq!(effect, DROPEFFECT_COPY);
    with_app(|a| -> std::result::Result<(), String> {
        assert!(!a.shelf_drag_active && a.expanded && a.page == 3);
        for path in &paths {
            assert!(a.state.shelf.contains(path));
        }
        let ripple = a.shelf_ripple.as_mut().unwrap();
        assert!((ripple.x - 365.).abs() <= 1. / scale && (ripple.y - 85.).abs() <= 1. / scale);
        ripple.started = Instant::now() - Duration::from_millis(180);
        a.draw();
        assert!(a.frame_clock.active());
        std::fs::create_dir_all(root.join("screenshots")).map_err(|e| e.to_string())?;
        a.renderer
            .as_ref()
            .unwrap()
            .save_png(&root.join("screenshots/shelf-drop-ripple.png"))?;
        a.shelf_ripple.as_mut().unwrap().started = Instant::now() - Duration::from_secs(1);
        a.animation_tick();
        assert!(a.shelf_ripple.is_none() && !a.frame_clock.active());
        Ok(())
    })
    .unwrap()?;
    results.push("PASS native Drop retains Unicode files and folders, places a themed ripple at the converted screen/client release point, and stops its frame clock after fading".into());
    effect = DROPEFFECT_COPY;
    target
        .DragEnter(&data, MODIFIERKEYS_FLAGS(1), point, &mut effect)
        .map_err(|e| e.to_string())?;
    target.DragLeave().map_err(|e| e.to_string())?;
    with_app(|a| {
        assert!(!a.shelf_drag_active);
        a.closing = Some(Instant::now() - Duration::from_secs(1));
        a.animation_tick();
        assert!(a.open_anim.unwrap().closing);
        a.open_anim.as_mut().unwrap().start = Instant::now() - Duration::from_secs(1);
        a.animation_tick();
        assert!(!a.expanded && !a.frame_clock.active());
    })
    .unwrap();
    results.push(
        "PASS DragLeave/cancel clears the drag hold and restores automatic notch closure".into(),
    );
    with_app(|a| a.state.pages[3] = false).unwrap();
    effect = DROPEFFECT_COPY;
    target
        .DragEnter(&data, MODIFIERKEYS_FLAGS(1), point, &mut effect)
        .map_err(|e| e.to_string())?;
    assert_eq!(effect, DROPEFFECT_NONE);
    with_app(|a| {
        assert!(!a.shelf_drag_active && !a.expanded);
        a.state.pages[3] = true;
    })
    .unwrap();
    // A new unsupported/missing drag must also release any previous target hold.
    effect = DROPEFFECT_COPY;
    target
        .DragEnter(&data, MODIFIERKEYS_FLAGS(1), point, &mut effect)
        .map_err(|e| e.to_string())?;
    assert_eq!(effect, DROPEFFECT_COPY);
    effect = DROPEFFECT_COPY;
    target
        .DragEnter(
            None::<&IDataObject>,
            MODIFIERKEYS_FLAGS(1),
            point,
            &mut effect,
        )
        .map_err(|e| e.to_string())?;
    assert_eq!(effect, DROPEFFECT_NONE);
    with_app(|a| assert!(!a.shelf_drag_active)).unwrap();
    effect = DROPEFFECT_MOVE;
    target
        .DragEnter(&data, MODIFIERKEYS_FLAGS(1), point, &mut effect)
        .map_err(|e| e.to_string())?;
    assert_eq!(effect, DROPEFFECT_NONE);
    results.push("PASS disabled Shelf, missing data and move-only sources are rejected without opening the notch or moving source files".into());
    with_app(|a| {
        crate::water::open(a);
        assert!(a.water_editor.is_some());
    })
    .unwrap();
    effect = DROPEFFECT_COPY;
    target
        .DragEnter(&data, MODIFIERKEYS_FLAGS(1), point, &mut effect)
        .map_err(|e| e.to_string())?;
    assert_eq!(effect, DROPEFFECT_NONE);
    with_app(|a| {
        assert!(a.water_editor.is_some() && !a.shelf_drag_active);
        a.water_editor = None;
    })
    .unwrap();
    assert!(paths.iter().all(|p| std::path::Path::new(p).exists()));
    results.push("PASS an inline editor keeps its draft during an incoming file drag; original files and folders stay in place".into());
    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ripple_is_finite_bounded_and_fades_completely() {
        for frame in 0..180 {
            for (radius, alpha) in Ripple::waves(frame as f32 / 60.) {
                assert!(radius.is_finite() && (0.0..=104.0).contains(&radius));
                assert!(alpha <= 68);
                if frame >= 36 {
                    assert_eq!(alpha, 0);
                }
            }
        }
        assert!(Ripple::waves(f32::NAN).iter().all(|(_, alpha)| *alpha == 0));
    }
}
