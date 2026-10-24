use crate::*;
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
