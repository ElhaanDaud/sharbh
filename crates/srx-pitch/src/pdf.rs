//! Deterministic pure-Rust tagged `PDF 1.7` (`16:9` `960x540 pt`) generator with `/Alt` accessibility tags.

use crate::deck::{LoadedPitch, format_epistemic_label};
use crate::error::PitchError;
use crate::png::rgba_to_rgb;
use crate::svg_render::{HERO_HEIGHT, HERO_WIDTH, rasterize_svg};
use flate2::Compression;
use flate2::write::ZlibEncoder;
use std::fmt::Write as _;
use std::io::Write;

const PAGE_W: f32 = 960.0;
const PAGE_H: f32 = 540.0;

pub fn build_pdf(loaded: &LoadedPitch) -> Result<Vec<u8>, PitchError> {
    let mut objs: Vec<Vec<u8>> = Vec::new();
    let add_obj = |objs: &mut Vec<Vec<u8>>, body: Vec<u8>| -> usize {
        objs.push(body);
        objs.len() // 1-indexed PDF object ID
    };

    // Reserve IDs 1..=6 for Catalog, Pages, Fonts, StructTreeRoot
    let catalog_id = add_obj(&mut objs, Vec::new());
    let pages_id = add_obj(&mut objs, Vec::new());
    let font_reg = add_obj(
        &mut objs,
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
            .to_vec(),
    );
    let font_bold = add_obj(
        &mut objs,
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>"
            .to_vec(),
    );
    let font_mono = add_obj(
        &mut objs,
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Courier-Bold /Encoding /WinAnsiEncoding >>"
            .to_vec(),
    );
    let struct_root_id = add_obj(&mut objs, Vec::new());

    let total = loaded.deck.slides.len();
    let mut page_ids = Vec::with_capacity(total);
    let mut fig_ids = Vec::with_capacity(total);

    for (idx, slide) in loaded.deck.slides.iter().enumerate() {
        let num = idx + 1;
        let canvas = rasterize_svg(&slide.svg_content)?;
        let rgb = rgba_to_rgb(&canvas.rgba);
        let compressed_rgb = zlib_compress(&rgb)?;
        let img_dict = format!(
            "<< /Type /XObject /Subtype /Image /Width {HERO_WIDTH} /Height {HERO_HEIGHT} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /FlateDecode /Length {} >>\nstream\n",
            compressed_rgb.len()
        );
        let mut img_body = img_dict.into_bytes();
        img_body.extend_from_slice(&compressed_rgb);
        img_body.extend_from_slice(b"\nendstream");
        let img_id = add_obj(&mut objs, img_body);

        let stream_text = render_page_stream(loaded, slide, num, total);
        let stream_bytes = zlib_compress(stream_text.as_bytes())?;
        let mut content_body = format!(
            "<< /Filter /FlateDecode /Length {} >>\nstream\n",
            stream_bytes.len()
        )
        .into_bytes();
        content_body.extend_from_slice(&stream_bytes);
        content_body.extend_from_slice(b"\nendstream");
        let content_id = add_obj(&mut objs, content_body);

        let page_obj = format!(
            "<< /Type /Page /Parent {pages_id} 0 R /MediaBox [0 0 {PAGE_W:.0} {PAGE_H:.0}] /StructParents {idx} /Resources << /Font << /F1 {font_reg} 0 R /F2 {font_bold} 0 R /F3 {font_mono} 0 R >> /XObject << /Im0 {img_id} 0 R >> >> /Contents {content_id} 0 R >>"
        );
        let page_id = add_obj(&mut objs, page_obj.into_bytes());
        page_ids.push(page_id);

        let alt = pdf_escape(&slide.hero_alt);
        let fig_obj = format!(
            "<< /Type /StructElem /S /Figure /P {struct_root_id} 0 R /Pg {page_id} 0 R /K 0 /Alt ({alt}) >>"
        );
        fig_ids.push(add_obj(&mut objs, fig_obj.into_bytes()));
    }

    let kids = page_ids
        .iter()
        .map(|id| format!("{id} 0 R"))
        .collect::<Vec<_>>()
        .join(" ");
    objs[pages_id - 1] = format!("<< /Type /Pages /Kids [{kids}] /Count {total} >>").into_bytes();

    let fig_kids = fig_ids
        .iter()
        .map(|id| format!("{id} 0 R"))
        .collect::<Vec<_>>()
        .join(" ");
    objs[struct_root_id - 1] = format!("<< /Type /StructTreeRoot /K [{fig_kids}] >>").into_bytes();

    objs[catalog_id - 1] = format!(
        "<< /Type /Catalog /Pages {pages_id} 0 R /Lang (en-US) /MarkInfo << /Marked true >> /StructTreeRoot {struct_root_id} 0 R >>"
    )
    .into_bytes();

    let info_id = add_obj(
        &mut objs,
        b"<< /Title (Sharbh Trinity Informational Thesis Deck) /Author (Sarvex Jatasra) /Producer (srx-pitch) /CreationDate (D:20261223000000Z) /ModDate (D:20261223000000Z) >>".to_vec(),
    );

    let mut out = Vec::new();
    out.extend_from_slice(b"%PDF-1.7\n%\xE2\xE3\xCF\xD3\n");
    let mut offsets = Vec::with_capacity(objs.len() + 1);
    offsets.push(0usize);
    for (idx, body) in objs.iter().enumerate() {
        offsets.push(out.len());
        let _ = writeln!(out, "{} 0 obj", idx + 1);
        out.extend_from_slice(body);
        out.extend_from_slice(b"\nendobj\n");
    }
    let xref_offset = out.len();
    let _ = writeln!(out, "xref\n0 {}", objs.len() + 1);
    out.extend_from_slice(b"0000000000 65535 f \n");
    for off in offsets.iter().skip(1) {
        let _ = writeln!(out, "{off:010} 00000 n ");
    }
    let _ = write!(
        out,
        "trailer\n<< /Size {} /Root {catalog_id} 0 R /Info {info_id} 0 R >>\nstartxref\n{xref_offset}\n%%EOF\n",
        objs.len() + 1
    );
    Ok(out)
}

fn render_page_stream(
    loaded: &LoadedPitch,
    slide: &crate::deck::PitchSlide,
    num: usize,
    total: usize,
) -> String {
    let mut s = String::new();
    // Canvas background #0D1117
    let _ = writeln!(s, "0.051 0.067 0.090 rg 0 0 960 540 re f");
    // Hero zone #161D29
    let _ = writeln!(s, "0.086 0.114 0.161 rg 20 38 764 482 re f");
    let _ = writeln!(s, "0.200 0.255 0.333 RG 0.8 w 20 38 764 482 re S");
    // Provenance Rail #070A0F
    let _ = writeln!(s, "0.027 0.039 0.059 rg 796 38 144 482 re f");
    let _ = writeln!(s, "0.392 0.455 0.545 RG 0.8 w 796 38 144 482 re S");

    // Eyebrow
    draw_text(
        &mut s,
        "F2",
        8.5,
        36.0,
        498.0,
        "0.918 0.345 0.047",
        &format!(
            "SLIDE {num:02} / {total:02} - SHARBH TRINITY - VERSION {}",
            loaded.facts.version
        ),
    );
    // Title
    draw_text(
        &mut s,
        "F2",
        19.0,
        36.0,
        472.0,
        "0.973 0.980 0.988",
        &slide.title,
    );
    // Lead
    draw_text(
        &mut s,
        "F1",
        10.5,
        36.0,
        452.0,
        "0.796 0.835 0.882",
        &slide.lead,
    );

    // Marked Figure XObject (16:9 hero diagram)
    let _ = writeln!(s, "/Figure << /MCID 0 >> BDC");
    let _ = writeln!(s, "q 528 0 0 297 138 142 cm /Im0 Do Q");
    let _ = writeln!(s, "EMC");

    // Bullets
    let mut by = 118.0f32;
    for b in &slide.bullets {
        draw_text(
            &mut s,
            "F1",
            9.5,
            36.0,
            by,
            "0.973 0.980 0.988",
            &format!("- {b}"),
        );
        by -= 16.0;
    }

    // Provenance Rail
    draw_text(
        &mut s,
        "F2",
        7.5,
        808.0,
        494.0,
        "0.580 0.639 0.722",
        "PROVENANCE RAIL",
    );
    let tier_rgb = match slide.epistemic_tier.as_str() {
        "shipped_001" => "0.290 0.871 0.502",
        "target_budget" => "0.961 0.620 0.043",
        "target_model_pre_revenue" => "0.918 0.345 0.047",
        "product_concept" => "0.220 0.741 0.973",
        _ => "0.796 0.835 0.882",
    };
    let tier_label = format_epistemic_label(&slide.epistemic_tier);
    draw_text(&mut s, "F2", 8.5, 808.0, 470.0, tier_rgb, tier_label);

    let mut fy = 438.0f32;
    for key in &slide.telemetry_refs {
        let (lbl, val) = loaded.resolve_fact(key);
        draw_text(
            &mut s,
            "F2",
            7.0,
            808.0,
            fy,
            "0.580 0.639 0.722",
            &lbl.to_ascii_uppercase(),
        );
        draw_text(
            &mut s,
            "F3",
            10.5,
            808.0,
            fy - 14.0,
            "0.973 0.980 0.988",
            &val,
        );
        fy -= 40.0;
    }

    // Disclaimer footer
    draw_text(
        &mut s,
        "F1",
        7.5,
        20.0,
        18.0,
        "0.580 0.639 0.722",
        &loaded.deck.disclaimer,
    );
    s
}

fn draw_text(out: &mut String, font: &str, size: f32, x: f32, y: f32, rgb: &str, text: &str) {
    let _ = writeln!(
        out,
        "BT {rgb} rg /{font} {size:.1} Tf {x:.1} {y:.1} Td ({}) Tj ET",
        pdf_escape(text)
    );
}

fn pdf_escape(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        let safe = match ch {
            '—' | '–' => '-',
            '·' | '•' => '-',
            '☠' => '*',
            c if c.is_ascii() => c,
            _ => ' ',
        };
        match safe {
            '(' => out.push_str("\\("),
            ')' => out.push_str("\\)"),
            '\\' => out.push_str("\\\\"),
            c if c.is_ascii_control() => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

fn zlib_compress(data: &[u8]) -> Result<Vec<u8>, PitchError> {
    let mut enc = ZlibEncoder::new(Vec::new(), Compression::new(6));
    enc.write_all(data)?;
    Ok(enc.finish()?)
}
