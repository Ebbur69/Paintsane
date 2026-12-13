use super::*;
use std::fs;
use std::path::Path;

fn dir(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("gs-{name}-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    root
}

fn app() -> PaintApp {
    let mut a = PaintApp::new(None, pen::new_feed());
    a.recovery_found.clear();
    a.new_canvas(41, 23);
    a.dirty = true;
    a
}

fn size(path: &Path) -> (u32, u32) {
    let doc = paint_formats::sai2_doc::load(path).unwrap().document;
    (doc.width, doc.height)
}

fn wait_for_save(a: &mut PaintApp) {
    let errors = a.recovery_job.take().unwrap().join().unwrap();
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn background_canvas_survives_switch_crash_and_restore() {
    let root = dir("multi-recover");
    let mut a = app();
    a.file = Some(root.join("first.sai2"));
    a.new_canvas(17, 9);
    assert!(!a.dirty && a.any_dirty());
    a.autosave_to(&root, Duration::from_secs(60));
    wait_for_save(&mut a);
    let first = root.join("recovery.sai2");
    assert_eq!(size(&first), (41, 23));
    a.dirty = true;
    a.autosave_to(&root, Duration::from_secs(60));
    wait_for_save(&mut a);
    let second = a.canvas.slot.as_ref().unwrap().file.clone();
    assert_ne!(first, second);
    assert_eq!(size(&second), (17, 9));
    assert!(recovery::pending(&root).is_empty());
    drop(a); // имитация прерывания без on_exit
    let mut b = app();
    b.recovery_found = recovery::pending(&root);
    assert_eq!(b.recovery_found.len(), 2);
    b.answer_recovery(true);
    b.answer_recovery(true);
    assert_eq!(b.tabs.len(), 3);
    let mut widths = vec![b.doc.width];
    widths.extend(b.tabs.iter().flatten().map(|t| t.doc.width));
    widths.sort();
    assert_eq!(widths, [17, 41, 41]);
    assert!(first.exists() && second.exists());
    let saved = root.join("saved.sai2");
    let current = b.canvas.slot.as_ref().unwrap().file.clone();
    b.save_to(saved.clone());
    assert_eq!(size(&saved), (b.doc.width, b.doc.height));
    assert!(!current.exists());
    assert!(first.exists() || second.exists());
    b.finish_recovery();
    assert!(!first.exists() && !second.exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn failed_restore_preserves_both_files_until_explicit_deletion() {
    let root = dir("bad-recovery");
    let file = root.join("recovery.sai2");
    let info = root.join("recovery.txt");
    fs::write(&file, b"broken").unwrap();
    fs::write(&info, b"first.sai2").unwrap();
    let mut a = app();
    a.recovery_found = recovery::pending(&root);
    a.answer_recovery(true);
    a.finish_recovery();
    assert_eq!(fs::read(&file).unwrap(), b"broken");
    assert_eq!(fs::read(&info).unwrap(), b"first.sai2");
    assert!(a.dirty);
    a.recovery_found = recovery::pending(&root);
    a.answer_recovery(false);
    assert!(!file.exists() && !info.exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn close_during_autosave_does_not_resurrect_a_backup() {
    let root = dir("close-recover");
    let mut a = app();
    a.autosave_to(&root, Duration::from_secs(60));
    a.close_tab(0);
    wait_for_save(&mut a);
    assert!(!root.join("recovery.sai2").exists());
    assert!(!root.join("recovery.txt").exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn save_as_follows_canvas_after_switch_and_renumbering() {
    let root = dir("owner");
    let file = root.join("chosen.sai2");
    let mut a = app();
    a.new_canvas(27, 18);
    a.dirty = true;
    let owner = a.canvas.id;
    a.file_dialog = Some((
        owner,
        files::test_reply(files::Ask::SaveAs, Some(file.clone())),
    ));
    a.new_canvas(17, 9);
    a.dirty = true;
    a.close_tab(0);
    a.poll_file_dialog();
    assert_eq!(size(&file), (27, 18));
    assert_eq!(a.canvas.id, owner);
    assert!(!a.dirty && a.any_dirty());
    assert_eq!(a.file.as_ref(), Some(&file));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn answers_for_closed_canvases_and_cancelled_exports_do_not_write() {
    let root = dir("late-dialog");
    let mut a = app();
    a.file = Some(root.join("art.sai2"));
    let path = a.export_default("png");
    fs::write(&path, b"previous").unwrap();
    a.file_dialog = Some((
        a.canvas.id,
        files::test_reply(files::Ask::Export("png"), None),
    ));
    a.poll_file_dialog();
    assert_eq!(fs::read(&path).unwrap(), b"previous");
    for ask in [files::Ask::SaveAs, files::Ask::Export("png")] {
        let owner = a.canvas.id;
        a.file_dialog = Some((owner, files::test_reply(ask, Some(path.clone()))));
        a.close_tab(0);
        assert_ne!(owner, a.canvas.id);
        a.poll_file_dialog();
        assert!(!path.with_extension("png.sai2").exists());
        assert_eq!(fs::read(&path).unwrap(), b"previous");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn overwrite_check_uses_the_final_extension() {
    let root = dir("extension");
    let base = root.join("drawing");
    let path = base.with_extension("sai2");
    fs::write(&path, b"previous").unwrap();
    let mut a = app();
    assert_eq!(save_target(base.to_str().unwrap()), path);
    assert_eq!(save_target("Drawing.PSD"), PathBuf::from("Drawing.PSD"));
    a.picked_write(a.canvas.id, files::Ask::SaveAs, base);
    assert_eq!(a.confirm_write.unwrap().2, path);
    assert_eq!(fs::read(&path).unwrap(), b"previous");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn fallback_export_waits_for_confirmation() {
    let root = dir("fallback-confirm");
    let path = root.join("existing.png");
    fs::write(&path, b"original").unwrap();
    let mut a = app();
    a.export_fallback(files::Ask::Export("png"), path.clone());
    assert_eq!(fs::read(&path).unwrap(), b"original");
    let (owner, ask, target) = a.confirm_write.take().unwrap();
    assert_eq!(target, path);
    a.complete_write(owner, ask, target);
    let (w, h, _) = paint_core::io::load_image(&path).unwrap();
    assert_eq!((w, h), (41, 23));
    fs::remove_dir_all(root).unwrap();
}
