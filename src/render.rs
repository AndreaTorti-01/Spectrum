//! Off-screen screenshots: `--render <surface> --theme light|dark --scale <f> [--frame] --out <file>`.
//!
//! Every window paints into an off-screen `Canvas` and only blits it to the screen at the end, so the same
//! `draw` code renders straight into a PNG here: no window is created, nothing takes focus or appears on
//! screen. The data is the fixed showcase state (`crate::showcase`), so the pictures look the same on any
//! machine and at any system DPI. Surfaces:
//!
//! - `main`, `gamut`, `profiles`: the client area, or with `--frame` inside a drawn Windows 11 frame
//!   (`ui::frame`). `hdr`: the HDR section of the main window (client rows between its two dividers).
//! - `traymenu`: a replica of the tray menu (`ui::traymenu`), which Windows draws for the real app.
//! - `layout`: JSON with the main window and gamut plot geometry the website points at.

use crate::showcase;
use crate::tray::MenuMonitor;
use crate::ui::draw::{Canvas, R};
use crate::ui::{frame, gamut_window, main_window, profiles_window, traymenu};
use std::fmt::Write as _;
use std::path::Path;

/// Stage color around the windows (frame corners, menu corners).
pub fn stage_color(dark: bool) -> u32 {
    if dark {
        0x202020
    } else {
        0xE9E6E1
    }
}

fn dpi_for(scale: f64) -> u32 {
    (96.0 * scale.clamp(0.25, 4.0)).round() as u32
}

/// `src` cropped to `r`.
fn crop(src: &mut Canvas, r: R) -> Option<Canvas> {
    let mut c = Canvas::new(r.w(), r.h())?;
    c.draw_canvas(-r.l, -r.t, src);
    Some(c)
}

fn main_offscreen(dpi: u32) -> main_window::Offscreen {
    main_window::Offscreen::new(showcase::state(), dpi)
}

fn gamut(dpi: u32) -> Option<Canvas> {
    let st = showcase::state();
    let (label, file) = st.monitors.first()?.sdr_options.first()?.clone();
    let prims = Some(showcase::monitor_edid().primaries);
    gamut_window::render_showcase(file, label, prims, 0, dpi)
}

fn menu_items() -> Vec<traymenu::Item> {
    let st = showcase::state();
    let mons: Vec<MenuMonitor> = st.monitors.iter().map(MenuMonitor::from_ui).collect();
    traymenu::items(&mons)
}

/// One surface as a canvas.
pub fn surface(name: &str, dark: bool, dpi: u32, framed: bool) -> Result<Canvas, String> {
    let backdrop = stage_color(dark);
    let frame_it = |c: Option<Canvas>, title: &str| -> Option<Canvas> {
        let mut c = c?;
        if framed {
            frame::framed(&mut c, title, dark, true, backdrop, dpi)
        } else {
            Some(c)
        }
    };
    let c = match name {
        "main" => frame_it(main_offscreen(dpi).render(), "Spectrum"),
        // Advanced collapsed (the Store's first screenshot).
        "main-simple" => {
            let mut st = showcase::state();
            st.advanced = false;
            frame_it(main_window::Offscreen::new(st, dpi).render(), "Spectrum")
        }
        "hdr" => {
            let m = main_offscreen(dpi);
            let (w, _) = m.size();
            let (t, b) = m.marks().hdr_rows;
            m.render().and_then(|mut c| crop(&mut c, R::new(0, t, w, b)))
        }
        "gamut" => frame_it(gamut(dpi), "Spectrum: compare gamuts"),
        "profiles" => frame_it(
            profiles_window::render_showcase(showcase::profiles(), dpi),
            "Spectrum: manage profiles",
        ),
        "traymenu" => traymenu::render(&menu_items(), dark, dpi, backdrop),
        _ => return Err(format!("unknown surface {name:?}")),
    };
    c.ok_or_else(|| format!("could not draw {name}"))
}

/// Geometry the website reads (`site/src/data/layout.json`), in logical pixels at 100%.
pub fn layout_json() -> String {
    let m = main_offscreen(96);
    let (w, h) = m.size();
    let k = m.marks();
    let pt = |r: R| format!("{{ \"x\": {}, \"y\": {} }}", r.r, (r.t + r.b) / 2);
    let (plot, (gw, gh), (x_min, x_max, y_max)) = gamut_window::plot_geometry(96);
    let mut o = String::new();
    let _ = writeln!(o, "{{");
    let _ = writeln!(o, "  \"main\": {{");
    let _ = writeln!(o, "    \"width\": {w},");
    let _ = writeln!(o, "    \"height\": {h},");
    let _ = writeln!(
        o,
        "    \"callouts\": [{}, {}, {}],",
        pt(k.monitor),
        pt(k.sdr),
        pt(k.read)
    );
    let _ = writeln!(o, "    \"hdrRows\": [{}, {}]", k.hdr_rows.0, k.hdr_rows.1);
    let _ = writeln!(o, "  }},");
    let _ = writeln!(o, "  \"gamut\": {{");
    let _ = writeln!(o, "    \"width\": {gw},");
    let _ = writeln!(o, "    \"height\": {gh},");
    let _ = writeln!(
        o,
        "    \"plot\": {{ \"left\": {}, \"top\": {}, \"right\": {}, \"bottom\": {} }},",
        plot.l, plot.t, plot.r, plot.b
    );
    let _ = writeln!(
        o,
        "    \"domain\": {{ \"xMin\": {x_min}, \"xMax\": {x_max}, \"yMax\": {y_max} }}"
    );
    let _ = writeln!(o, "  }}");
    let _ = writeln!(o, "}}");
    o
}

/// `--render`: writes `name` to `out`. Returns the process exit code.
pub fn run(name: &str, dark: bool, scale: f64, framed: bool, out: Option<&Path>) -> i32 {
    crate::ui::draw::set_forced_theme(Some(dark));
    let Some(out) = out else {
        crate::util::log("render: --out is required");
        return 2;
    };
    let dpi = dpi_for(scale);
    let result = match name {
        "layout" => std::fs::write(out, layout_json()).map_err(|e| e.to_string()),
        _ => surface(name, dark, dpi, framed)
            .and_then(|mut c| std::fs::write(out, c.to_png()).map_err(|e| e.to_string())),
    };
    match result {
        Ok(()) => 0,
        Err(e) => {
            crate::util::log(&format!("render {name}: {e}"));
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_matches_the_main_window_geometry() {
        let j = layout_json();
        assert!(
            j.contains("\"width\": 440,") && j.contains("\"height\": 654,"),
            "{j}"
        );
        assert!(
            j.contains("{ \"x\": 234, \"y\": 60 }, { \"x\": 420, \"y\": 160 }, { \"x\": 84, \"y\": 224 }"),
            "{j}"
        );
        assert!(j.contains("\"hdrRows\": [232, 585]"), "{j}");
    }

    #[test]
    fn surfaces_have_the_screenshot_sizes() {
        let size = |name: &str, dpi: u32, framed: bool| {
            let c = surface(name, false, dpi, framed).unwrap();
            (c.width(), c.height())
        };
        assert_eq!(size("main", 192, false), (880, 1308));
        assert_eq!(size("main", 96, true), (442, 681));
        let (w, h) = size("main-simple", 96, true);
        assert!(w == 442 && h < 681, "Advanced collapsed is shorter: {h}");
        assert_eq!(size("hdr", 96, false), (440, 353));
        assert_eq!(size("traymenu", 96, false), (224, 244));
    }

    #[test]
    fn every_surface_renders() {
        for name in ["main", "main-simple", "hdr", "gamut", "profiles", "traymenu"] {
            // `dark` picks the stage, frame and menu colors; the window theme is global (`--theme`).
            for dark in [false, true] {
                let c = surface(name, dark, 96, false).unwrap_or_else(|e| panic!("{name}: {e}"));
                assert!(c.width() > 0 && c.height() > 0, "{name}");
            }
        }
        let (gamut, framed) = (
            surface("gamut", true, 96, false).unwrap(),
            surface("gamut", true, 96, true).unwrap(),
        );
        assert!(framed.width() > gamut.width() && framed.height() > gamut.height());
        assert!(surface("nope", false, 96, false).is_err());
    }

    #[test]
    fn scale_maps_to_a_clamped_dpi() {
        assert_eq!(dpi_for(1.0), 96);
        assert_eq!(dpi_for(1.5), 144);
        assert_eq!(dpi_for(100.0), 384);
        assert_eq!(dpi_for(0.0), 24);
    }

    #[test]
    fn crop_takes_the_rect() {
        let mut src = Canvas::new(4, 4).unwrap();
        src.clear(0);
        src.fill_rect(R::new(1, 1, 3, 3), 0xFFFFFF);
        let mut c = crop(&mut src, R::new(1, 1, 3, 3)).unwrap();
        assert_eq!((c.width(), c.height()), (2, 2));
        assert!(c.pixels().iter().all(|&p| p == 0xFFFFFF));
    }

    #[test]
    fn png_has_the_canvas_size() {
        let mut c = Canvas::new(7, 3).unwrap();
        let png = c.to_png();
        assert_eq!(&png[1..4], b"PNG");
        assert_eq!(u32::from_be_bytes(png[16..20].try_into().unwrap()), 7);
        assert_eq!(u32::from_be_bytes(png[20..24].try_into().unwrap()), 3);
    }
}
