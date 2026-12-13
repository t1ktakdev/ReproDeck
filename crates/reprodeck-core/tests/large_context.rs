//! Deterministic fixture for scan, selection and project profile storage.
use reprodeck_core::{
    context_compiler::{compile_context, ContextRequest},
    db::init_db,
    project_intelligence::{analyze_project, load_profile, save_profile},
};
use std::{fs, time::Instant};
use tempfile::tempdir;

#[test]
#[ignore = "writes up to 20001 tiny fixture files; run explicitly"]
fn large_context() {
    for count in [100, 1500, 20_001] {
        let directory = tempdir().unwrap();
        let root = directory.path().join("fixture");
        fs::create_dir(&root).unwrap();
        let body = "fn sample_widget() {}\n".repeat(10);
        for i in 0..count {
            fs::write(root.join(format!("module_{i:05}.rs")), &body).unwrap();
        }
        let db = init_db(&directory.path().join("profile.sqlite")).unwrap();
        let start = Instant::now();
        let profile = analyze_project(&root).unwrap();
        let scan = start.elapsed();
        let start = Instant::now();
        let packet = compile_context(&root, &ContextRequest::bounded("widget", 5, 8000)).unwrap();
        let selection = start.elapsed();
        let start = Instant::now();
        save_profile(&db, &profile).unwrap();
        let write = start.elapsed();
        let start = Instant::now();
        let read_back = load_profile(&db, &profile.root_path).unwrap();
        let read = start.elapsed();
        assert_eq!(read_back.as_ref(), Some(&profile));
        assert_eq!(packet.stats.files_ranked, count.min(20_000));
        assert_eq!(packet.stats.candidate_scan_truncated, count > 20_000);
        assert!(packet.stats.packet_truncated);
        assert_eq!(packet.snippets.len(), 5);
        assert!(packet.stats.selected_chars <= 8_000);
        eprintln!(
            "files={count} scan={scan:?} selection={selection:?} write={write:?} read={read:?}"
        );
    }
}
