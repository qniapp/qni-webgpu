use super::{build_sdf_bytes, texture_id, GateGlyph, RASTER_SIZE};
use eframe::egui;

#[test]
fn cold_texture_is_allocated_once_and_reused() {
    let ctx = egui::Context::default();
    ctx.begin_pass(egui::RawInput::default());
    let first = texture_id(&ctx, GateGlyph::H);
    let second = texture_id(&ctx, GateGlyph::H);
    let output = ctx.end_pass();
    let uploads = output
        .textures_delta
        .set
        .iter()
        .filter(|(id, _)| *id == first)
        .count();
    assert_eq!((first == second, uploads), (true, 1));
}

#[test]
fn each_editor_allocates_its_own_glyph_texture() {
    let first = egui::Context::default();
    let second = egui::Context::default();
    first.begin_pass(egui::RawInput::default());
    texture_id(&first, GateGlyph::H);
    let _ = first.end_pass();
    second.begin_pass(egui::RawInput::default());
    let id = texture_id(&second, GateGlyph::H);
    let output = second.end_pass();
    assert!(output
        .textures_delta
        .set
        .iter()
        .any(|(uploaded, _)| *uploaded == id));
}

#[test]
fn runtime_sdf_has_expected_dimensions() {
    let sdf = build_sdf_bytes(GateGlyph::H);
    assert_eq!(sdf.len(), RASTER_SIZE * RASTER_SIZE);
}

#[test]
fn runtime_sdf_contains_interior_values() {
    let sdf = build_sdf_bytes(GateGlyph::H);
    assert!(sdf.iter().any(|&v| v > 160));
}

#[test]
fn runtime_sdf_contains_exterior_values() {
    let sdf = build_sdf_bytes(GateGlyph::H);
    assert!(sdf.iter().any(|&v| v < 55));
}

#[test]
fn every_glyph_mask_decodes_to_full_raster_size() {
    assert!(GateGlyph::ALL
        .iter()
        .all(|&glyph| build_sdf_bytes(glyph).len() == RASTER_SIZE * RASTER_SIZE));
}
