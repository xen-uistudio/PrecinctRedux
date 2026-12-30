fn main() {
    // Der Spielcode gehört fest an 0x400000. Unsere EXE liegt immer weit davon entfernt, und alle
    // Zeiger bleiben unter 2 GB, wie es das Spiel von 1998 kennt.
    for a in ["/DYNAMICBASE:NO", "/BASE:0x20000000", "/LARGEADDRESSAWARE:NO"] {
        println!("cargo:rustc-link-arg-bins={a}");
    }
    tauri_build::build();
}
