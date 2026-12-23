//! Founder-recorded audio/video pipeline (`Interop` `ffmpeg`), WebVTT captions, and `8 MiB` cap.

use crate::deck::LoadedPitch;
use crate::error::PitchError;
use crate::svg_render::render_svg_to_png;
use srx_research::sha256::sha256_hex;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Hard raw byte ceiling per Cloudflare Pages pitch media file (`8 MiB`).
pub const MAX_PAGES_MEDIA_BYTES: u64 = 8 * 1024 * 1024;

#[derive(Debug, Clone)]
pub struct RenderedMediaManifest {
    pub video_mp4: String,
    pub audio_m4a: Option<String>,
    pub audio_opus: Option<String>,
    pub captions_vtt: String,
    pub poster_png: String,
    pub silent_visual_only: bool,
}

/// Renders deterministic WebVTT captions from `pitch/script.yaml`.
#[must_use]
pub fn generate_webvtt(loaded: &LoadedPitch) -> String {
    let mut out = String::from("WEBVTT\n\n");
    let mut offset_sec = 0u32;
    let mut cue_num = 1usize;
    for sc in &loaded.script.slides {
        for cue in &sc.captions {
            let start = fmt_vtt_ts(offset_sec + cue.start_sec);
            let end = fmt_vtt_ts(offset_sec + cue.end_sec);
            let _ = writeln!(out, "{cue_num}\n{start} --> {end}\n{}\n", cue.text);
            cue_num += 1;
        }
        offset_sec = offset_sec.saturating_add(sc.duration_sec);
    }
    out
}

fn fmt_vtt_ts(total_sec: u32) -> String {
    let h = total_sec / 3600;
    let m = (total_sec % 3600) / 60;
    let s = total_sec % 60;
    format!("{h:02}:{m:02}:{s:02}.000")
}

/// Writes a founder recording guide mapping each slide to exact filenames and `script_sha256` keys.
pub fn write_recording_guide(loaded: &LoadedPitch, out_path: &Path) -> Result<(), PitchError> {
    if let Some(parent) = out_path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    let mut md = String::from(
        "# Sharbh Trinity Pitch — Founder Recording Guide\n\n\
Founder voice only. Synthetic TTS (such as Kokoro-82M) is disallowed.\n\
Record mono 48 kHz `.wav`, `.m4a`, or `.flac` clips named `<slide_id>-<sha12>.wav` (or `<slide_id>.wav`).\n\n\
| # | Slide ID | Duration (s) | Key (`sha12`) | Narration Script |\n\
| :--- | :--- | ---: | :--- | :--- |\n",
    );
    for (idx, sc) in loaded.script.slides.iter().enumerate() {
        let sha12 = &sc.script_sha256[..12];
        let _ = writeln!(
            md,
            "| {} | `{}` | {} | `{sha12}` | {} |",
            idx + 1,
            sc.slide_id,
            sc.duration_sec,
            sc.narration.replace('|', "\\|")
        );
    }
    fs::write(out_path, md.as_bytes())?;
    Ok(())
}

/// Finds a founder-recorded audio clip for `slide_id` (preferring `<slide_id>-<sha12>.<ext>`).
pub fn find_slide_audio(audio_dir: &Path, slide_id: &str, script_sha256: &str) -> Option<PathBuf> {
    let sha12 = &script_sha256[..12];
    for ext in ["wav", "m4a", "flac", "opus", "mp3"] {
        let keyed = audio_dir.join(format!("{slide_id}-{sha12}.{ext}"));
        if keyed.is_file() {
            return Some(keyed);
        }
    }
    for ext in ["wav", "m4a", "flac", "opus", "mp3"] {
        let plain = audio_dir.join(format!("{slide_id}.{ext}"));
        if plain.is_file() {
            return Some(plain);
        }
    }
    None
}

/// Renders CFR H.264 `.mp4`, optional `.m4a` + `.opus` audio, `.vtt` captions, and `.png` poster
/// using external `Interop` `ffmpeg`. Fails closed when founder audio is missing unless
/// `silent_visual_only` is explicitly requested.
pub fn render_media(
    loaded: &LoadedPitch,
    audio_dir: Option<&Path>,
    out_dir: &Path,
    silent_visual_only: bool,
) -> Result<RenderedMediaManifest, PitchError> {
    let mut clips: Vec<PathBuf> = Vec::new();
    if !silent_visual_only {
        let dir = audio_dir.ok_or_else(|| {
            PitchError::MediaTool(
                "Founder-recorded audio required (--audio-dir <dir>). Synthetic TTS is disallowed. \
                 Run `cargo xtask pitch script-sheet` for clip names, or pass --silent-visual-only for a visual-only smoke render."
                    .to_owned(),
            )
        })?;
        let mut missing = Vec::new();
        for sc in &loaded.script.slides {
            match find_slide_audio(dir, &sc.slide_id, &sc.script_sha256) {
                Some(p) => clips.push(p),
                None => missing.push(format!("{}-{}", sc.slide_id, &sc.script_sha256[..12])),
            }
        }
        if !missing.is_empty() {
            return Err(PitchError::MediaTool(format!(
                "Missing founder audio clip(s) in {}: {}. Synthetic TTS fallback is disallowed.",
                dir.display(),
                missing.join(", ")
            )));
        }
    }

    ensure_ffmpeg()?;
    fs::create_dir_all(out_dir)?;
    let work_dir = out_dir.join(".tmp-frames");
    if work_dir.exists() {
        let _ = fs::remove_dir_all(&work_dir);
    }
    fs::create_dir_all(&work_dir)?;

    let res = render_media_inner(loaded, &clips, &work_dir, out_dir, silent_visual_only);
    let _ = fs::remove_dir_all(&work_dir);
    res
}

fn render_media_inner(
    loaded: &LoadedPitch,
    clips: &[PathBuf],
    work_dir: &Path,
    out_dir: &Path,
    silent_visual_only: bool,
) -> Result<RenderedMediaManifest, PitchError> {
    // 1. Render timeless hero PNG frames (zero baked RepoFacts).
    let mut concat_txt = String::new();
    let mut poster_bytes = Vec::new();
    for (idx, slide) in loaded.deck.slides.iter().enumerate() {
        let png = render_svg_to_png(&slide.svg_content)?;
        if idx == 0 {
            poster_bytes = png.clone();
        }
        let frame_name = format!("frame-{:02}.png", idx + 1);
        let frame_path = work_dir.join(&frame_name);
        fs::write(&frame_path, &png)?;
        let dur = loaded
            .script_for(&slide.id)
            .map(|s| s.duration_sec)
            .unwrap_or(20);
        let _ = writeln!(concat_txt, "file '{frame_name}'\nduration {dur}");
    }
    // Repeat final frame per ffmpeg concat demuxer contract.
    if let Some(last_idx) = loaded.deck.slides.len().checked_sub(1) {
        let last_name = format!("frame-{:02}.png", last_idx + 1);
        let _ = writeln!(concat_txt, "file '{last_name}'");
    }
    let frames_list = work_dir.join("frames.txt");
    fs::write(&frames_list, concat_txt.as_bytes())?;

    let tmp_mp4 = work_dir.join("sharbh-pitch.mp4");
    let mut audio_m4a_name = None;
    let mut audio_opus_name = None;

    if silent_visual_only {
        run_ffmpeg(&[
            "-y",
            "-v",
            "error",
            "-f",
            "concat",
            "-safe",
            "0",
            "-i",
            &frames_list.to_string_lossy(),
            "-c:v",
            "libx264",
            "-r",
            "2",
            "-fps_mode",
            "cfr",
            "-g",
            "4",
            "-profile:v",
            "main",
            "-level",
            "4.0",
            "-pix_fmt",
            "yuv420p",
            "-crf",
            "28",
            "-movflags",
            "+faststart",
            "-an",
            &tmp_mp4.to_string_lossy(),
        ])?;
    } else {
        let mut audio_concat = String::new();
        for clip in clips {
            let abs_clip = fs::canonicalize(clip)?;
            let escaped = abs_clip.display().to_string().replace('\'', "'\\''");
            let _ = writeln!(audio_concat, "file '{escaped}'");
        }
        let audio_list = work_dir.join("audio.txt");
        fs::write(&audio_list, audio_concat.as_bytes())?;

        let tmp_m4a = work_dir.join("sharbh-pitch.m4a");
        let tmp_opus = work_dir.join("sharbh-pitch.opus");
        run_ffmpeg(&[
            "-y",
            "-v",
            "error",
            "-f",
            "concat",
            "-safe",
            "0",
            "-i",
            &audio_list.to_string_lossy(),
            "-ac",
            "1",
            "-ar",
            "48000",
            "-c:a",
            "aac",
            "-b:a",
            "96k",
            "-movflags",
            "+faststart",
            &tmp_m4a.to_string_lossy(),
        ])?;
        run_ffmpeg(&[
            "-y",
            "-v",
            "error",
            "-f",
            "concat",
            "-safe",
            "0",
            "-i",
            &audio_list.to_string_lossy(),
            "-ac",
            "1",
            "-ar",
            "48000",
            "-c:a",
            "libopus",
            "-b:a",
            "64k",
            &tmp_opus.to_string_lossy(),
        ])?;
        run_ffmpeg(&[
            "-y",
            "-v",
            "error",
            "-f",
            "concat",
            "-safe",
            "0",
            "-i",
            &frames_list.to_string_lossy(),
            "-i",
            &tmp_m4a.to_string_lossy(),
            "-c:v",
            "libx264",
            "-r",
            "2",
            "-fps_mode",
            "cfr",
            "-g",
            "4",
            "-profile:v",
            "main",
            "-level",
            "4.0",
            "-pix_fmt",
            "yuv420p",
            "-crf",
            "28",
            "-c:a",
            "copy",
            "-shortest",
            "-movflags",
            "+faststart",
            &tmp_mp4.to_string_lossy(),
        ])?;

        audio_m4a_name = Some(write_content_addressed(
            out_dir,
            "sharbh-pitch.m4a",
            &fs::read(&tmp_m4a)?,
        )?);
        audio_opus_name = Some(write_content_addressed(
            out_dir,
            "sharbh-pitch.opus",
            &fs::read(&tmp_opus)?,
        )?);
    }

    let video_mp4 = write_content_addressed(out_dir, "sharbh-pitch.mp4", &fs::read(&tmp_mp4)?)?;
    let vtt = generate_webvtt(loaded);
    let captions_vtt = write_content_addressed(out_dir, "captions.vtt", vtt.as_bytes())?;
    let poster_png = write_content_addressed(out_dir, "poster.png", &poster_bytes)?;

    Ok(RenderedMediaManifest {
        video_mp4,
        audio_m4a: audio_m4a_name,
        audio_opus: audio_opus_name,
        captions_vtt,
        poster_png,
        silent_visual_only,
    })
}

pub fn write_content_addressed(
    out_dir: &Path,
    suffix: &str,
    bytes: &[u8],
) -> Result<String, PitchError> {
    if (bytes.len() as u64) > MAX_PAGES_MEDIA_BYTES {
        return Err(PitchError::BudgetExceeded(format!(
            "Media artifact '{suffix}' is {} bytes, exceeding 8 MiB ({MAX_PAGES_MEDIA_BYTES} bytes) cap.",
            bytes.len()
        )));
    }
    let sha = sha256_hex(bytes);
    let filename = format!("{sha}-{suffix}");
    fs::write(out_dir.join(&filename), bytes)?;
    Ok(filename)
}

fn ensure_ffmpeg() -> Result<(), PitchError> {
    let status = Command::new("ffmpeg")
        .arg("-version")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
    match status {
        Ok(s) if s.success() => Ok(()),
        _ => Err(PitchError::MediaTool(
            "External Interop binary 'ffmpeg' was not found on PATH.".to_owned(),
        )),
    }
}

fn run_ffmpeg(args: &[&str]) -> Result<(), PitchError> {
    let output = Command::new("ffmpeg")
        .args(args)
        .output()
        .map_err(|e| PitchError::MediaTool(format!("Failed to spawn ffmpeg: {e}")))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(PitchError::MediaTool(format!(
            "ffmpeg exited with {}: {}",
            output.status,
            stderr.trim()
        )));
    }
    Ok(())
}
