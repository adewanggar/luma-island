use std::{cell::Cell, sync::Mutex};
use windows::{
    core::*,
    Win32::{
        Foundation::*,
        System::{Com::*, Ole::*, SystemServices::MODIFIERKEYS_FLAGS},
        UI::Shell::*,
    },
};
use windows_sys::Win32::System::Memory::*;
static PENDING: Mutex<Vec<String>> = Mutex::new(Vec::new());
pub fn take_pending() -> Vec<String> {
    std::mem::take(&mut *PENDING.lock().unwrap_or_else(|e| e.into_inner()))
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
    hwnd: isize,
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
            let accepted = data.is_some_and(|d| d.QueryGetData(&format()).is_ok());
            self.accept.set(accepted);
            *effect = if accepted {
                DROPEFFECT_COPY
            } else {
                DROPEFFECT_NONE
            };
        }
        Ok(())
    }
    fn DragOver(&self, _: MODIFIERKEYS_FLAGS, _: &POINTL, effect: *mut DROPEFFECT) -> Result<()> {
        unsafe {
            *effect = if self.accept.get() {
                DROPEFFECT_COPY
            } else {
                DROPEFFECT_NONE
            };
        }
        Ok(())
    }
    fn DragLeave(&self) -> Result<()> {
        self.accept.set(false);
        Ok(())
    }
    fn Drop(
        &self,
        data: Option<&IDataObject>,
        _: MODIFIERKEYS_FLAGS,
        _: &POINTL,
        effect: *mut DROPEFFECT,
    ) -> Result<()> {
        unsafe {
            if let Some(data) = data {
                if let Ok(files) = read(data) {
                    PENDING
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .extend(files);
                    windows_sys::Win32::UI::WindowsAndMessaging::PostMessageW(
                        self.hwnd as _,
                        crate::WM_DROP_LIST,
                        0,
                        0,
                    );
                    *effect = DROPEFFECT_COPY;
                    return Ok(());
                }
            }
            *effect = DROPEFFECT_NONE;
        }
        Ok(())
    }
}
pub unsafe fn register(hwnd: windows_sys::Win32::Foundation::HWND) -> Option<IDropTarget> {
    let target: IDropTarget = Target {
        hwnd: hwnd as isize,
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
    path: String,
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
            let names = crate::wide(&self.path);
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
    let data: IDataObject = FileData { path: path.into() }.into();
    let source: IDropSource = Source.into();
    let mut effect = DROPEFFECT_NONE;
    let _ = DoDragDrop(
        &data,
        &source,
        DROPEFFECT_COPY | DROPEFFECT_LINK,
        &mut effect,
    );
}
