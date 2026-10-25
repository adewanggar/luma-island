use crate::*;
pub unsafe fn choose_widget(a: &mut App) {
    use windows::Win32::{
        System::Com::*,
        UI::Shell::{Common::COMDLG_FILTERSPEC, *},
    };
    let result = (|| -> windows::core::Result<String> {
        let picker: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_ALL)?;
        picker.SetOptions(picker.GetOptions()? | FOS_FILEMUSTEXIST | FOS_FORCEFILESYSTEM)?;
        picker.SetTitle(&windows::core::HSTRING::from("Import a Luma widget"))?;
        picker.SetFileTypes(&[COMDLG_FILTERSPEC {
            pszName: windows::core::w!("Luma widget (*.luma-widget.json)"),
            pszSpec: windows::core::w!("*.luma-widget.json;*.json"),
        }])?;
        picker.Show(windows::Win32::Foundation::HWND(a.hwnd))?;
        let path = picker.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
        let text = path.to_string();
        CoTaskMemFree(Some(path.0.cast()));
        Ok(text?)
    })();
    if let Ok(path) = result {
        match widgets::read_package(std::path::Path::new(&path)) {
            Ok(manifest) => widgets::review(a, manifest, false),
            Err(error) => a.widgets.status = error,
        }
    }
    let mut point = POINT { x: 0, y: 0 };
    let hovered =
        !a.synthetic_input && GetCursorPos(&mut point) != 0 && WindowFromPoint(point) == a.hwnd;
    a.restore_hover_after_picker(hovered);
}
pub unsafe fn choose_calendar(a: &mut App) {
    use windows::Win32::{
        System::Com::*,
        UI::Shell::{Common::COMDLG_FILTERSPEC, *},
    };
    let result = (|| -> windows::core::Result<String> {
        let picker: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_ALL)?;
        picker.SetOptions(picker.GetOptions()? | FOS_FILEMUSTEXIST)?;
        picker.SetTitle(&windows::core::HSTRING::from("Import a calendar into Luma"))?;
        picker.SetFileTypes(&[COMDLG_FILTERSPEC {
            pszName: windows::core::w!("iCalendar (*.ics)"),
            pszSpec: windows::core::w!("*.ics"),
        }])?;
        picker.Show(windows::Win32::Foundation::HWND(a.hwnd))?;
        let path = picker.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
        let text = path.to_string();
        CoTaskMemFree(Some(path.0.cast()));
        Ok(text?)
    })();
    if let Ok(path) = result {
        a.overview.status = match a.overview.calendar.import_file(std::path::Path::new(&path)) {
            Ok(report) => report.summary(),
            Err(error) => error,
        };
        a.overview.scroll = 0;
        a.overview.invalidate();
    }
    let mut point = POINT { x: 0, y: 0 };
    let hovered =
        !a.synthetic_input && GetCursorPos(&mut point) != 0 && WindowFromPoint(point) == a.hwnd;
    a.restore_hover_after_picker(hovered);
}
pub unsafe fn choose_files(a: &mut App) {
    use windows::Win32::{System::Com::*, UI::Shell::*};
    let result = (|| -> windows::core::Result<Vec<String>> {
        let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_ALL)?;
        dialog.SetOptions(dialog.GetOptions()? | FOS_ALLOWMULTISELECT | FOS_FILEMUSTEXIST)?;
        dialog.SetTitle(&windows::core::HSTRING::from("Add to Luma shelf"))?;
        dialog.Show(windows::Win32::Foundation::HWND(a.hwnd))?;
        let files = dialog.GetResults()?;
        let mut out = Vec::new();
        for i in 0..files.GetCount()? {
            let p = files.GetItemAt(i)?.GetDisplayName(SIGDN_FILESYSPATH)?;
            out.push(p.to_string()?);
            CoTaskMemFree(Some(p.0.cast()));
        }
        Ok(out)
    })();
    if let Ok(files) = result {
        a.add_files(files);
    }
    // Success, cancellation and setup failures all restore the same hover state.
    let mut point = POINT { x: 0, y: 0 };
    let hovered =
        !a.synthetic_input && GetCursorPos(&mut point) != 0 && WindowFromPoint(point) == a.hwnd;
    a.restore_hover_after_picker(hovered);
}
