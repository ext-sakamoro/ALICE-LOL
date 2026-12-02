//! Reference frames of a moving word: pixels worked out by hand, the rules of the raster, and
//! the golden frame hashes every platform must reproduce
//!
//! The golden hashes are recorded constants: every leg of the CI matrix (Linux `x86_64`,
//! Windows, macOS aarch64, debug and release) compares against the same values, so a platform
//! that draws different bits goes red.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::float_cmp)]

use std::path::Path;

use alice_lol::motion_frame::{
    frame_hash, frame_luminance, frame_semantics_fingerprints, measured_frame_semantics_id,
    probe_word, render_frame, Frame, FrameError, Glyph, Word, FRAME_PROBE_LAW, FRAME_SEMANTICS_ID,
    FRAME_SEMANTICS_PINS, PX_PER_EM,
};
use alice_lol::motion_law::{MotionLaw, MOTION_SEMANTICS_ID};
use alice_sdf::sdf2d::Sdf2dNode;

fn hex(b: &[u8]) -> String {
    use std::fmt::Write as _;
    b.iter().fold(String::new(), |mut s, x| {
        let _ = write!(s, "{x:02x}");
        s
    })
}

fn still(channels: &str) -> MotionLaw {
    MotionLaw::from_file(&format!("law still\nkind motion\nperiod 1000\n{channels}")).unwrap()
}

/// A circle of radius 63/256 em whose centre is level with row 64's pixel centres, so the
/// pixel 63/256 em to its right has its centre exactly on the edge
fn disc(alpha_lum: &str) -> (Word, MotionLaw) {
    let word = Word {
        glyphs: vec![Glyph {
            shape: Sdf2dNode::circle(63.0 / 256.0),
            origin: [0.5, 1.0 - 64.5 / 128.0],
        }],
        width_em: 1.0,
        height_em: 1.0,
    };
    (word, still(alpha_lum))
}

/// The four stored values of pixel `(x, y)`
fn rgba(f: &Frame, x: u32, y: u32) -> [u8; 4] {
    let i = ((y * f.width + x) * 4) as usize;
    [
        f.pixels[i],
        f.pixels[i + 1],
        f.pixels[i + 2],
        f.pixels[i + 3],
    ]
}

/// The stored red of a pixel (a white glyph's red, green and blue are equal)
fn at(f: &Frame, x: u32, y: u32) -> u8 {
    rgba(f, x, y)[0]
}

fn draw(word: &Word, law: &MotionLaw) -> Frame {
    render_frame(word, &law.bind(&[]).unwrap(), 0).unwrap()
}

#[test]
fn pixels_are_coverage_times_alpha_and_luminance_stored_halves_up() {
    let (word, law) = disc("");
    let f = draw(&word, &law);
    assert_eq!(
        (f.width, f.height, f.pixels.len()),
        (128, 128, 128 * 128 * 4)
    );
    // the centre is inside (white, opaque), far corners outside (transparent)
    assert_eq!(rgba(&f, 64, 64), [255; 4]);
    assert_eq!(rgba(&f, 0, 0), [0; 4]);
    // pixel 95's centre is 95.5/128 - 0.5 = 63/256 em right of the centre: on the edge, so
    // coverage 0.5, stored floor(0.5 * 255 + 0.5) = 128
    assert_eq!(rgba(&f, 95, 64), [128; 4]);
    // the next pixel out is 1/128 em outside: coverage 0.5 - 1 < 0
    assert_eq!(rgba(&f, 96, 64), [0; 4]);

    let (word, law) = disc("channel alpha = 0.5\nchannel luminance = 0.9\n");
    let f = draw(&word, &law);
    // inside: colour 1 * 0.9 premultiplied by alpha 0.5 = 0.45, stored floor(115.25) = 115;
    // alpha 0.5, floor(128) = 128
    assert_eq!(rgba(&f, 64, 64), [115, 115, 115, 128]);
    // on the edge: alpha 0.5 * 0.5 = 0.25 (floor(64.25) = 64), colour 0.9 * 0.25 = 0.225
    // (floor(57.875) = 57)
    assert_eq!(rgba(&f, 95, 64), [57, 57, 57, 64]);
}

#[test]
fn hue_saturation_and_lightness_colour_the_glyph() {
    let colour = |hsl: &str| rgba(&draw(&disc(hsl).0, &disc(hsl).1), 64, 64);
    let full = "channel saturation = 1\nchannel lightness = 0.5\n";
    // the three primaries at hue 0, 1/3 and 2/3 of a turn
    assert_eq!(
        colour(&format!("channel hue = 0\n{full}")),
        [255, 0, 0, 255]
    );
    assert_eq!(
        colour(&format!("channel hue = 1 / 3\n{full}")),
        [0, 255, 0, 255]
    );
    assert_eq!(
        colour(&format!("channel hue = 2 / 3\n{full}")),
        [0, 0, 255, 255]
    );
    // a turn and a half is half a turn: cyan
    assert_eq!(
        colour(&format!("channel hue = 1.5\n{full}")),
        [0, 255, 255, 255]
    );
    // lightness 1 is white and 0 black whatever the hue; saturation 0 is grey
    assert_eq!(
        colour("channel hue = 0.3\nchannel lightness = 1\n"),
        [255; 4]
    );
    assert_eq!(
        colour("channel hue = 0.3\nchannel lightness = 0\n"),
        [0, 0, 0, 255]
    );
    assert_eq!(
        colour("channel hue = 0.3\nchannel saturation = 0\nchannel lightness = 0.5\n"),
        [128, 128, 128, 255]
    );
    // luminance scales the colour, not the alpha
    assert_eq!(
        colour(&format!("channel hue = 0\n{full}channel luminance = 0.5\n")),
        [128, 0, 0, 255]
    );
}

#[test]
fn glow_is_a_halo_outside_the_shape() {
    // pixel 96's centre is 1/128 em outside the edge: no coverage, the halo
    // (1 - (1/128) / (1/8))^2 = (15/16)^2 = 0.87890625, stored floor(224.12) = 224
    let f = draw(&disc("channel glow = 1\n").0, &disc("channel glow = 1\n").1);
    assert_eq!(rgba(&f, 96, 64), [224; 4]);
    // half the glow, half the halo: 0.439453125, floor(112.56) = 112
    let f = draw(
        &disc("channel glow = 0.5\n").0,
        &disc("channel glow = 0.5\n").1,
    );
    assert_eq!(rgba(&f, 96, 64), [112; 4]);
    // the halo ends 1/8 em (16 pixels) out: pixel 111's centre is there
    assert_eq!(rgba(&f, 111, 64), [0; 4]);
    // the edge pixel: coverage 0.5, the rest of it the halo
    let f = draw(&disc("channel glow = 1\n").0, &disc("channel glow = 1\n").1);
    assert_eq!(rgba(&f, 95, 64), [255; 4]);
    // without glow the pixel outside is empty, and the halo takes the glyph's colour
    assert_eq!(rgba(&draw(&disc("").0, &disc("").1), 96, 64), [0; 4]);
    let red = "channel glow = 1\nchannel saturation = 1\nchannel lightness = 0.5\n";
    assert_eq!(
        rgba(&draw(&disc(red).0, &disc(red).1), 96, 64),
        [224, 0, 0, 224]
    );
}

#[test]
fn a_later_glyph_is_laid_over_an_earlier_one() {
    let two = |channels: &str| {
        let (mut word, law) = disc(channels);
        word.glyphs.push(word.glyphs[0].clone());
        rgba(&draw(&word, &law), 64, 64)
    };
    // glyph 0 red, glyph 1 blue
    let colours = "channel hue = 2 * i / 3\nchannel saturation = 1\nchannel lightness = 0.5\n";
    // a half-transparent red under an opaque blue: blue
    assert_eq!(
        two(&format!("{colours}channel alpha = 0.5 + 0.5 * i\n")),
        [0, 0, 255, 255]
    );
    // an opaque red under a half-transparent blue: half of each, opaque
    assert_eq!(
        two(&format!("{colours}channel alpha = 1 - 0.5 * i\n")),
        [128, 0, 128, 255]
    );
}

#[test]
fn the_luminance_of_a_frame_weights_red_green_and_blue() {
    let one = |p: [u8; 4]| {
        frame_luminance(&Frame {
            width: 1,
            height: 1,
            pixels: p.to_vec(),
        })
    };
    assert_eq!(one([255, 0, 0, 255]), 0.2126);
    assert_eq!(one([0, 255, 0, 255]), 0.7152);
    assert_eq!(one([0, 0, 255, 255]), 0.0722);
    assert_eq!(one([255, 255, 255, 255]), 1.0);
    // alpha does not count: the colour is already premultiplied
    assert_eq!(one([51, 51, 51, 0]), 0.2);
}

#[test]
fn channels_move_scale_and_dilate_the_glyph() {
    // an offset of one pixel moves the edge by one pixel
    let (word, law) = disc(&format!(
        "channel offset_x = {}\n",
        1.0 / f64::from(PX_PER_EM)
    ));
    let f = draw(&word, &law);
    assert_eq!((at(&f, 96, 64), at(&f, 97, 64)), (128, 0));
    // dilating by one pixel grows the radius by one pixel
    let (word, law) = disc(&format!(
        "channel dilate = {}\n",
        1.0 / f64::from(PX_PER_EM)
    ));
    let f = render_frame(&word, &law.bind(&[]).unwrap(), 0).unwrap();
    assert_eq!((at(&f, 96, 64), at(&f, 97, 64)), (128, 0));
    // scale 2 doubles the radius about the glyph's origin to 126/256 em: pixel 126's centre is
    // 125/256 em out (half a pixel inside, coverage 1), pixel 127's is 127/256 em out (half a
    // pixel outside, coverage 0)
    let (word, law) = disc("channel scale = 2\n");
    let f = render_frame(&word, &law.bind(&[]).unwrap(), 0).unwrap();
    assert_eq!((at(&f, 126, 64), at(&f, 127, 64)), (255, 0));
    assert_eq!(at(&f, 95, 64), 255);
}

#[test]
fn the_order_of_the_glyphs_does_not_change_a_still_frame() {
    let law = still("");
    let b = law.bind(&[]).unwrap();
    let mut word = probe_word();
    let a = render_frame(&word, &b, 0).unwrap();
    word.glyphs.reverse();
    assert_eq!(render_frame(&word, &b, 0).unwrap(), a);
}

#[test]
fn frames_that_cannot_be_drawn_say_why() {
    let law = still("");
    let b = law.bind(&[]).unwrap();
    let mut word = probe_word();
    for w in [0.0, -1.0, f32::NAN, 33.0] {
        word.width_em = w;
        assert_eq!(
            render_frame(&word, &b, 0).unwrap_err(),
            FrameError::Size,
            "{w}"
        );
    }
    let empty = Word {
        glyphs: vec![],
        width_em: 1.0,
        height_em: 1.0,
    };
    assert_eq!(
        render_frame(&empty, &b, 0).unwrap_err(),
        FrameError::GlyphCount
    );
    let zero = still("channel scale = phase\n");
    assert!(matches!(
        render_frame(&probe_word(), &zero.bind(&[]).unwrap(), 0).unwrap_err(),
        FrameError::Motion(_)
    ));
}

/// The heartbeat law on the probe word at four instants of a beat: the hashes every platform
/// must reproduce
#[test]
fn the_heartbeat_frames_are_the_recorded_ones() {
    let text = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../laws/motion/heartbeat.law"),
    )
    .unwrap();
    let law = MotionLaw::from_file(&text).unwrap();
    let b = law.bind(&[("bpm", 60.0), ("depth", 0.1)]).unwrap();
    let word = probe_word();
    let got: Vec<String> = [0, 100, 300, 600]
        .iter()
        .map(|&t| hex(&frame_hash(&render_frame(&word, &b, t).unwrap())))
        .collect();
    // printed so a run on another target shows the values it computed (scripts/frame_targets.sh
    // runs this test with --nocapture and checks the line)
    println!("heartbeat frame hashes: {}", got.join(" "));
    assert_eq!(got, GOLDEN_HEARTBEAT, "{got:#?}");
    // the swell is visible: the frames at the two swells differ from the rest frame, and the
    // rest frames at the start and between beats are the same
    assert_ne!(got[1], got[3]);
    assert_ne!(got[2], got[3]);
    assert_eq!(got[0], got[3]);
}

const GOLDEN_HEARTBEAT: [&str; 4] = [
    "7537574e89350b07cbca9975f7d0c76bddd8db054b726be3a4f5accc5c284185",
    "e9c6474553971cb99024214d6d924f00305166d26c1e87f192bd4241e2afca7d",
    "b6d387b0202f3b296f4b0d642d136922d38d14d4c6f18a77366821f9cc3e2600",
    "7537574e89350b07cbca9975f7d0c76bddd8db054b726be3a4f5accc5c284185",
];

#[test]
fn the_frame_semantics_are_their_own_and_measured() {
    assert_ne!(FRAME_SEMANTICS_ID, MOTION_SEMANTICS_ID);
    let measured = frame_semantics_fingerprints();
    assert_eq!(measured.len(), FRAME_SEMANTICS_PINS.len());
    for ((name, pinned), (m_name, m)) in FRAME_SEMANTICS_PINS.iter().zip(&measured) {
        assert_eq!(name, m_name);
        assert_eq!(
            hex(m),
            hex(pinned),
            "pin `{name}` is not the measured behaviour"
        );
    }
    assert_eq!(
        alice_lol::law_id::fold_semantics_pins(FRAME_SEMANTICS_PINS),
        FRAME_SEMANTICS_ID
    );
    assert_eq!(measured_frame_semantics_id(), FRAME_SEMANTICS_ID);
    assert!(MotionLaw::from_file(FRAME_PROBE_LAW).is_ok());
}
