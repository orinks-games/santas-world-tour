//! Use the built executable, not just a source string, on Windows.
fn subsystem(bytes: &[u8]) -> Option<u16> {
    if bytes.get(..2)? != b"MZ" {
        return None;
    }
    let off = u32::from_le_bytes(bytes.get(60..64)?.try_into().ok()?) as usize;
    let header = bytes.get(off..)?;
    if header.get(..4)? != b"PE\0\0" {
        return None;
    }
    let word = |i: usize| Some(u16::from_le_bytes(header.get(i..i + 2)?.try_into().ok()?));
    if word(20)? < 70 || !matches!(word(24)?, 0x10b | 0x20b) {
        return None;
    }
    word(24 + 68)
}
#[test]
fn gui_in_debug_and_release() {
    let main = include_str!("../src/main.rs");
    assert!(main.contains(r#"#![cfg_attr(windows, windows_subsystem = "windows")]"#));
    let exe = std::env::var_os("RIDE_TEST_PE")
        .or_else(|| cfg!(windows).then(|| env!("CARGO_BIN_EXE_santas-world-tour").into()));
    if let Some(path) = exe {
        let bytes = std::fs::read(path).unwrap();
        assert_eq!(
            subsystem(&bytes),
            Some(2),
            "expected IMAGE_SUBSYSTEM_WINDOWS_GUI"
        );
    }
}
#[test]
fn pe_parser_distinguishes_console_and_gui() {
    let mut image = [0u8; 256];
    assert_eq!(subsystem(&image), None);
    image[..2].copy_from_slice(b"MZ");
    image[60] = 96;
    image[96..100].copy_from_slice(b"PE\0\0");
    image[116] = 112;
    for magic in [0x10bu16, 0x20b] {
        image[120..122].copy_from_slice(&magic.to_le_bytes());
        for id in [2, 3] {
            image[188] = id;
            assert_eq!(subsystem(&image), Some(id as u16));
            assert_eq!(subsystem(&image[..189]), None);
        }
    }
}
