#[path = "build_support/arithmetic_codegen.rs"]
mod arithmetic_codegen;
#[path = "build_support/glyph_atlases.rs"]
mod glyph_atlases;

use std::fs;
use std::io::BufReader;
use std::path::{Path, PathBuf};

const ICONS: [(&str, &str); 30] = [
    ("H", "h.png"),
    ("X", "x.png"),
    ("Y", "y.png"),
    ("Z", "z.png"),
    ("PLUS", "plus.png"),
    ("SQRTX", "sqrtx.png"),
    ("SQRTXDAGGER", "sqrtxdagger.png"),
    ("SQRTY", "sqrty.png"),
    ("SQRTYDAGGER", "sqrtydagger.png"),
    ("QUARTERX", "quarterx.png"),
    ("QUARTERXDAGGER", "quarterxdagger.png"),
    ("QUARTERY", "quartery.png"),
    ("QUARTERYDAGGER", "quarterydagger.png"),
    ("S", "s.png"),
    ("SDAGGER", "sdagger.png"),
    ("T", "t.png"),
    ("TDAGGER", "tdagger.png"),
    ("P", "p.png"),
    ("RX", "rx.png"),
    ("RY", "ry.png"),
    ("RZ", "rz.png"),
    ("RXX", "rxx.png"),
    ("RYY", "ryy.png"),
    ("RZZ", "rzz.png"),
    ("QFT", "qft.png"),
    ("QFTDAGGER", "qftdagger.png"),
    ("REVERSE", "reverse.png"),
    ("PHASEGRADIENT", "phasegradient.png"),
    ("DIGIT0", "digit0.png"),
    ("DIGIT1", "digit1.png"),
];
const RASTER_SIZE: u32 = 256;
const SDF_PX_RANGE: f32 = 32.0;
const EDGE_ALPHA: u8 = 128;

fn main() {
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("manifest dir"));
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").expect("out dir"));
    arithmetic_codegen::generate(&manifest_dir, &out_dir);
    glyph_atlases::generate(&manifest_dir, &out_dir);
    let out_path = out_dir.join("gate_icon_mask.rs");
    let mut generated = String::new();
    generated.push_str(&format!(
        "pub(super) const RASTER_SIZE: usize = {RASTER_SIZE};\n"
    ));
    generated.push_str(&format!(
        "pub(super) const SDF_PX_RANGE: f32 = {SDF_PX_RANGE:.1};\n"
    ));

    for (symbol, file_name) in ICONS {
        let path = manifest_dir.join("assets/icons").join(file_name);
        println!("cargo:rerun-if-changed={}", path.display());
        let alpha = read_png_alpha(&path);
        let inside: Vec<bool> = alpha.iter().map(|&value| value >= EDGE_ALPHA).collect();
        assert!(
            inside.iter().any(|&v| v),
            "{} must have interior pixels",
            path.display()
        );
        assert!(
            inside.iter().any(|&v| !v),
            "{} must have exterior pixels",
            path.display()
        );
        let mask_rle = encode_binary_rle(&inside);
        generated.push_str(&format!("pub(super) const {symbol}_MASK_RLE: &[u16] = &["));
        for run in mask_rle {
            generated.push_str(&format!("{run},"));
        }
        generated.push_str("];\n");
    }

    fs::write(out_path, generated).expect("write generated icon mask data");
}

fn read_png_alpha(path: &Path) -> Vec<u8> {
    let file = fs::File::open(path).unwrap_or_else(|error| {
        panic!("failed to open {}: {error}", path.display());
    });
    let decoder = png::Decoder::new(BufReader::new(file));
    let mut reader = decoder.read_info().unwrap_or_else(|error| {
        panic!("failed to read {}: {error}", path.display());
    });
    let mut buffer = vec![0; reader.output_buffer_size().expect("png output size")];
    let info = reader.next_frame(&mut buffer).unwrap_or_else(|error| {
        panic!("failed to decode {}: {error}", path.display());
    });
    assert_eq!(
        (info.width, info.height, info.color_type, info.bit_depth),
        (
            RASTER_SIZE,
            RASTER_SIZE,
            png::ColorType::Rgba,
            png::BitDepth::Eight
        ),
        "{} must be a 256×256 8-bit RGBA PNG",
        path.display()
    );
    let alpha = buffer[..info.buffer_size()]
        .as_chunks::<4>()
        .0
        .iter()
        .map(|rgba| rgba[3])
        .collect::<Vec<_>>();
    assert!(
        alpha.iter().any(|value| *value > 0),
        "{} must contain visible glyph pixels",
        path.display()
    );
    alpha
}

fn encode_binary_rle(mask: &[bool]) -> Vec<u16> {
    let mut runs = Vec::new();
    let mut current = false;
    let mut count: usize = 0;
    for &pixel in mask {
        if pixel == current {
            count += 1;
        } else {
            runs.push(u16::try_from(count).expect("run length fits in u16"));
            current = pixel;
            count = 1;
        }
    }
    if count > 0 {
        runs.push(u16::try_from(count).expect("run length fits in u16"));
    }
    runs
}
