//! Subtitles the app draws itself (softsubs): Crunchyroll's subtitle files, ASS (most) or WebVTT, read into timed
//! lines. Only what a TV needs to show them over the picture is kept: the text, when, and whether it belongs at the
//! top (signs and on-screen text: an `\an7`–`\an9` alignment, a top-aligned style, or a placed `\pos`) or the bottom.
//! Fonts, colours and karaoke effects are dropped; vector drawings are left out.

use std::time::Duration;

use anyhow::{Result, bail};

/// A line (or lines) on screen from `start` until `end`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cue {
    pub start: Duration,
    pub end: Duration,
    /// lines separated by `\n`
    pub text: String,
    /// at the top of the picture (signs) rather than the bottom (dialogue)
    pub top: bool,
}

/// A subtitle file's cues, by start time.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Track {
    pub cues: Vec<Cue>,
}

impl Track {
    /// The cues on screen at `at`: the bottom ones first, each group in the order they began.
    pub fn at(&self, at: Duration) -> impl Iterator<Item = &Cue> {
        // cues are sorted by start: everything after the first that starts later is later still
        let until = self.cues.partition_point(|cue| cue.start <= at);
        self.cues[..until].iter().filter(move |cue| at < cue.end)
    }

    /// When what's on screen at `at` changes next: a line comes up or goes.
    pub fn next_change(&self, at: Duration) -> Option<Duration> {
        let until = self.cues.partition_point(|cue| cue.start <= at);
        self.at(at).map(|cue| cue.end).chain(self.cues.get(until).map(|cue| cue.start)).min()
    }
}

impl Track {
    /// Moves every line `ms` later (earlier when negative).
    pub fn shift(&mut self, ms: i64) {
        let moved = |at: Duration| Duration::from_millis((at.as_millis() as i64 + ms).max(0) as u64);
        for cue in &mut self.cues {
            (cue.start, cue.end) = (moved(cue.start), moved(cue.end));
        }
        self.cues.retain(|cue| cue.end > cue.start);
    }

    /// When its dialogue starts, in milliseconds.
    fn starts(&self) -> Vec<i64> {
        self.cues.iter().filter(|cue| !cue.top).map(|cue| cue.start.as_millis() as i64).collect()
    }
}

/// Two lines start together when they're this close (ms): translations don't split them quite alike.
const TOGETHER: i64 = 150;
/// A file is out of step from this much (ms): less could be the way it was timed.
const OUT_OF_STEP: i64 = 1000;
/// Looked for up to this far each way (ms), a step at a time.
const FARTHEST: i64 = 60_000;
const STEP: i64 = 100;
/// Files with fewer lines (signs only, a dub's) say too little.
const ENOUGH_LINES: usize = 40;

/// The start in `others` (sorted) nearest to `at`, if it's together with it: how much later it is.
fn together(at: i64, others: &[i64]) -> Option<i64> {
    let next = others.partition_point(|other| *other < at);
    let near = |index: usize| others.get(index).map(|other| other - at);
    [next.checked_sub(1).and_then(near), near(next)].into_iter().flatten().min_by_key(|gap| gap.abs()).filter(|gap| gap.abs() <= TOGETHER)
}

/// The share of `starts` that, moved by `shift`, start together with one of `others`.
fn fits(starts: &[i64], others: &[i64], shift: i64) -> f64 {
    starts.iter().filter(|at| together(*at + shift, others).is_some()).count() as f64 / starts.len().max(1) as f64
}

/// The shift that brings the most of `starts` together with `others`, and the share it does.
fn best_shift(starts: &[i64], others: &[i64]) -> (i64, f64) {
    let (mut best, mut share) = (0i64, fits(starts, others, 0));
    for shift in (-FARTHEST / STEP..=FARTHEST / STEP).map(|step| step * STEP) {
        let fit = fits(starts, others, shift);
        if fit > share || (fit == share && shift.abs() < best.abs()) {
            (best, share) = (shift, fit);
        }
    }
    // to the millisecond: the middle of what's left between the lines that start together
    let mut left: Vec<i64> = starts.iter().filter_map(|at| together(at + best, others)).collect();
    left.sort_unstable();
    (best + left.get(left.len() / 2).copied().unwrap_or(0), share)
}

/// How much later (ms; earlier when negative) `track` has to go to be in step with the picture, when the same
/// episode's files in other languages show it isn't: people talk when they talk, so lines start together in every
/// language. Crunchyroll has files a whole number of seconds off, in the picture too when they're burned in.
///
/// The files vote. Those that fall into place with `track` as it is are with it; those that do once it's moved, all by
/// the same, are against it, and `track` is moved when they're more (two at least). In a tie, the side with
/// `original` is right: the place in `others` of the language Crunchyroll times first (English), if `track` isn't it.
pub fn out_of_step(track: &Track, others: &[&Track], original: Option<usize>) -> Option<i64> {
    let starts = track.starts();
    if starts.len() < ENOUGH_LINES {
        return None;
    }
    // what each says: how much later `track` should be, and the share of it that falls into place then
    let votes: Vec<(usize, i64, f64)> = others
        .iter()
        .enumerate()
        .filter_map(|(index, other)| {
            let other = other.starts();
            let (shift, share) = if other.len() < ENOUGH_LINES { return None } else { best_shift(&starts, &other) };
            (share >= 0.5).then_some((index, shift, share))
        })
        .collect();
    let with = 1 + votes.iter().filter(|(_, shift, _)| shift.abs() < OUT_OF_STEP).count();
    let side = |shift: i64| votes.iter().filter(move |(_, other, _)| (other - shift).abs() <= 2 * TOGETHER);
    let against = votes.iter().filter(|(_, shift, _)| shift.abs() >= OUT_OF_STEP);
    // the biggest side, and in it the file that fits best
    let &(_, shift, share) = against.max_by(|a, b| side(a.1).count().cmp(&side(b.1).count()).then(a.2.total_cmp(&b.2)))?;
    let (count, has_original) = (side(shift).count(), side(shift).any(|(index, ..)| Some(*index) == original));
    (share >= 0.6 && count >= 2 && (count > with || (count == with && has_original))).then_some(shift)
}

/// Reads a subtitle file in `format` ("ass", "vtt"; anything else is tried as both).
pub fn parse(data: &[u8], format: &str) -> Result<Track> {
    let text = String::from_utf8_lossy(data);
    let text = text.trim_start_matches('\u{feff}');
    let track = match format.to_ascii_lowercase().as_str() {
        "ass" | "ssa" => parse_ass(text),
        "vtt" | "webvtt" => parse_vtt(text),
        _ if text.contains("[Events]") => parse_ass(text),
        _ => parse_vtt(text),
    };
    if track.cues.is_empty() && !text.trim().is_empty() {
        bail!("no subtitles could be read from the {format} file");
    }
    Ok(track)
}

fn finish(mut cues: Vec<Cue>) -> Track {
    cues.retain(|cue| cue.end > cue.start && !cue.text.trim().is_empty());
    cues.sort_by_key(|cue| (cue.start, cue.end));
    // the same line in several layers (outline, shadow, fill) is one line on a TV
    cues.dedup_by(|b, a| a.start == b.start && a.end == b.end && a.text == b.text && a.top == b.top);
    Track { cues }
}

// ---- ASS ----

/// `H:MM:SS.cc`
fn ass_time(text: &str) -> Option<Duration> {
    let mut parts = text.trim().split(':');
    let (hours, minutes, seconds) = (parts.next()?, parts.next()?, parts.next()?);
    let (seconds, fraction) = seconds.split_once('.').unwrap_or((seconds, "0"));
    let fraction: String = fraction.chars().chain("000".chars()).take(3).collect();
    let ms = hours.parse::<u64>().ok()? * 3_600_000
        + minutes.parse::<u64>().ok()? * 60_000
        + seconds.parse::<u64>().ok()? * 1000
        + fraction.parse::<u64>().ok()?;
    Some(Duration::from_millis(ms))
}

fn parse_ass(text: &str) -> Track {
    let mut section = String::new();
    let mut style_format: Vec<String> = Vec::new();
    // style name (lowercase) -> top aligned
    let mut top_styles: Vec<(String, bool)> = Vec::new();
    let mut event_format: Vec<String> = Vec::new();
    let mut cues = Vec::new();
    for line in text.lines() {
        let line = line.trim_end_matches('\r');
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            section = trimmed.to_ascii_lowercase();
            continue;
        }
        let Some((key, value)) = line.split_once(':') else { continue };
        let key = key.trim().to_ascii_lowercase();
        let fields = |format: &[String]| -> Vec<String> {
            // the last field (Text) keeps its commas
            value.splitn(format.len().max(1), ',').map(|field| field.trim().to_string()).collect()
        };
        match (section.as_str(), key.as_str()) {
            ("[v4+ styles]" | "[v4 styles]", "format") => {
                style_format = value.split(',').map(|field| field.trim().to_ascii_lowercase()).collect();
            }
            ("[v4+ styles]" | "[v4 styles]", "style") => {
                let values = fields(&style_format);
                let get = |name: &str| style_format.iter().position(|f| f == name).and_then(|at| values.get(at));
                if let (Some(name), Some(alignment)) = (get("name"), get("alignment")) {
                    // numpad positions: 7-9 on top (the SSA v4 values 5-7 too)
                    let alignment: u32 = alignment.parse().unwrap_or(2);
                    let top = if section == "[v4 styles]" { (5..=7).contains(&alignment) } else { alignment >= 7 };
                    top_styles.push((name.to_ascii_lowercase(), top));
                }
            }
            ("[events]", "format") => {
                event_format = value.split(',').map(|field| field.trim().to_ascii_lowercase()).collect();
            }
            ("[events]", "dialogue") => {
                if event_format.is_empty() {
                    event_format = ["layer", "start", "end", "style", "name", "marginl", "marginr", "marginv", "effect", "text"]
                        .iter()
                        .map(|f| f.to_string())
                        .collect();
                }
                let values = fields(&event_format);
                let get = |name: &str| event_format.iter().position(|f| f == name).and_then(|at| values.get(at));
                let (Some(start), Some(end), Some(raw)) = (get("start"), get("end"), get("text")) else { continue };
                let (Some(start), Some(end)) = (ass_time(start), ass_time(end)) else { continue };
                let style_top = get("style")
                    .and_then(|style| top_styles.iter().find(|(name, _)| *name == style.to_ascii_lowercase()))
                    .is_some_and(|(_, top)| *top);
                if let Some((text, top)) = ass_text(raw) {
                    cues.push(Cue { start, end, text, top: top.unwrap_or(style_top) });
                }
            }
            _ => {}
        }
    }
    finish(cues)
}

/// An event's text without its override tags, and where the tags put it (`Some(true)`: top). `None` for a drawing.
fn ass_text(raw: &str) -> Option<(String, Option<bool>)> {
    let mut out = String::with_capacity(raw.len());
    let mut top = None;
    let mut rest = raw;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let Some(close) = rest[open..].find('}') else {
            rest = &rest[open..];
            break;
        };
        let tags = &rest[open + 1..open + close];
        for tag in tags.split('\\').map(str::trim) {
            // a vector drawing (\p1 and up) isn't text
            if let Some(level) = tag.strip_prefix('p')
                && level.parse::<u32>().is_ok_and(|level| level > 0)
            {
                return None;
            }
            if let Some(alignment) = tag.strip_prefix("an").and_then(|a| a.parse::<u32>().ok()) {
                top = Some(alignment >= 7);
            } else if tag.starts_with("pos(") || tag.starts_with("move(") {
                // placed by hand: on-screen text (a sign), out of the dialogue's way
                top.get_or_insert(true);
            }
        }
        rest = &rest[open + close + 1..];
    }
    out.push_str(rest);
    let text = out.replace("\\N", "\n").replace("\\n", "\n").replace("\\h", "\u{a0}");
    let text: Vec<&str> = text.lines().map(str::trim).filter(|line| !line.is_empty()).collect();
    if text.is_empty() {
        return None;
    }
    Some((text.join("\n"), top))
}

// ---- WebVTT ----

/// `HH:MM:SS.mmm` or `MM:SS.mmm`
fn vtt_time(text: &str) -> Option<Duration> {
    let text = text.trim().replace(',', ".");
    let parts: Vec<&str> = text.split(':').collect();
    let (hours, minutes, seconds) = match parts.as_slice() {
        [h, m, s] => (h.parse::<u64>().ok()?, m.parse::<u64>().ok()?, *s),
        [m, s] => (0, m.parse::<u64>().ok()?, *s),
        _ => return None,
    };
    let (seconds, fraction) = seconds.split_once('.').unwrap_or((seconds, "0"));
    let fraction: String = fraction.chars().chain("000".chars()).take(3).collect();
    Some(Duration::from_millis(
        hours * 3_600_000 + minutes * 60_000 + seconds.parse::<u64>().ok()? * 1000 + fraction.parse::<u64>().ok()?,
    ))
}

fn parse_vtt(text: &str) -> Track {
    let mut cues = Vec::new();
    let mut lines = text.lines().map(|line| line.trim_end_matches('\r')).peekable();
    while let Some(line) = lines.next() {
        let Some((start, rest)) = line.split_once("-->") else { continue };
        let mut rest = rest.split_whitespace();
        let (Some(start), Some(end)) = (vtt_time(start), rest.next().and_then(vtt_time)) else { continue };
        // a line setting near the top ("line:10%", "line:0")
        let top = rest.any(|setting| {
            setting.strip_prefix("line:").is_some_and(|value| {
                let value = value.split(',').next().unwrap_or("").trim_end_matches('%');
                value.parse::<f32>().is_ok_and(|line| if setting.contains('%') { line < 50.0 } else { (0.0..3.0).contains(&line) })
            })
        });
        let mut body = Vec::new();
        while let Some(text) = lines.peek() {
            if text.trim().is_empty() {
                break;
            }
            body.push(strip_vtt_tags(text));
            lines.next();
        }
        let text: Vec<String> = body.iter().map(|line| line.trim().to_string()).filter(|line| !line.is_empty()).collect();
        cues.push(Cue { start, end, text: text.join("\n"), top });
    }
    finish(cues)
}

fn strip_vtt_tags(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_tag = false;
    for c in text.chars() {
        match c {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            _ if !in_tag => out.push(c),
            _ => {}
        }
    }
    out.replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">").replace("&nbsp;", "\u{a0}")
}

/// Whether the app's font draws a language's subtitles (Inter: Latin, Greek, Cyrillic). The others (Arabic, Hindi,
/// Tamil, Telugu, Thai, Chinese, Japanese, Korean) are burned into the picture instead.
pub fn drawable(locale: &str) -> bool {
    let language = locale.split(['-', '_']).next().unwrap_or("").to_ascii_lowercase();
    !matches!(language.as_str(), "ar" | "hi" | "ta" | "te" | "th" | "zh" | "ja" | "ko" | "he" | "fa" | "ur" | "bn")
}

#[cfg(test)]
mod tests {
    use super::*;

    const ASS: &str = "\u{feff}[Script Info]\r
Title: Episode 1\r
PlayResY: 1080\r
\r
[V4+ Styles]\r
Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding\r
Style: Default,Arial,60,&H00FFFFFF,&H000000FF,&H00000000,&H00000000,0,0,0,0,100,100,0,0,1,3,0,2,40,40,40,1\r
Style: Top,Arial,60,&H00FFFFFF,&H000000FF,&H00000000,&H00000000,0,0,0,0,100,100,0,0,1,3,0,8,40,40,40,1\r
\r
[Events]\r
Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\r
Dialogue: 0,0:00:01.50,0:00:04.00,Default,,0,0,0,,Hello, {\\i1}world{\\i0}!\\NSecond line\r
Dialogue: 1,0:00:01.50,0:00:04.00,Default,,0,0,0,,Hello, {\\i1}world{\\i0}!\\NSecond line\r
Comment: 0,0:00:02.00,0:00:03.00,Default,,0,0,0,,not shown\r
Dialogue: 0,0:00:03.00,0:00:05.00,Top,,0,0,0,,The top style\r
Dialogue: 0,0:00:06.00,0:00:07.00,Default,,0,0,0,,{\\an8}Tagged to the top\r
Dialogue: 0,0:00:08.00,0:00:09.00,Default,,0,0,0,,{\\pos(960,200)\\fs40}A SIGN\r
Dialogue: 0,0:00:08.00,0:00:09.00,Default,,0,0,0,,{\\p1}m 0 0 l 100 0 100 100 0 100{\\p0}\r
Dialogue: 0,0:00:10.00,0:00:11.00,Default,,0,0,0,,{\\an8\\pos(1,2)}\\h\r
Dialogue: 0,1:02:03.04,1:02:04.00,Default,,0,0,0,,Late\r
";

    #[test]
    fn ass_lines_their_times_and_places() {
        let track = parse(ASS.as_bytes(), "ass").unwrap();
        let texts: Vec<(&str, bool)> = track.cues.iter().map(|cue| (cue.text.as_str(), cue.top)).collect();
        assert_eq!(
            texts,
            vec![
                ("Hello, world!\nSecond line", false),
                ("The top style", true),
                ("Tagged to the top", true),
                ("A SIGN", true),
                ("Late", false),
            ],
            "layers deduplicated, comments, drawings and empty lines left out"
        );
        assert_eq!(track.cues[0].start, Duration::from_millis(1500));
        assert_eq!(track.cues[0].end, Duration::from_millis(4000));
        assert_eq!(track.cues[4].start, Duration::from_millis(3_723_040));
    }

    #[test]
    fn whats_on_screen_at_a_time() {
        let track = parse(ASS.as_bytes(), "ass").unwrap();
        let at = |ms: u64| track.at(Duration::from_millis(ms)).map(|cue| cue.text.clone()).collect::<Vec<_>>();
        assert!(at(1000).is_empty());
        assert_eq!(at(1500), vec!["Hello, world!\nSecond line"]);
        assert_eq!(at(3500), vec!["Hello, world!\nSecond line", "The top style"], "overlapping cues both show");
        assert!(at(4000).iter().all(|text| text != "Hello, world!\nSecond line"), "the end is exclusive");
        assert!(at(5500).is_empty());
    }

    /// An episode's worth of lines, 2 to 9 s apart; `every`: a translation that joins some of them.
    fn episode(shift: i64, every: usize) -> Track {
        let (mut at, mut seed) = (20_000i64, 7u64);
        let mut cues = Vec::new();
        for index in 0..320usize {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            at += 2000 + (seed >> 33) as i64 % 7000;
            if index % every != every - 1 {
                // timed by hand: a few frames either way
                let start = Duration::from_millis((at + shift + (seed >> 40) as i64 % 80 * (every as i64 % 2)).max(0) as u64);
                cues.push(Cue { start, end: start + Duration::from_millis(1500), text: format!("line {index}"), top: false });
            }
        }
        Track { cues }
    }

    #[test]
    fn a_file_out_of_step_with_the_others_is_told_by_how_much() {
        // Dragon Ball Super 77 in Spanish: 15.1 s early, burned in too
        let (english, portuguese, french) = (episode(0, 50), episode(-80, 9), episode(60, 4));
        let spanish = episode(-15_113, 13);
        let shift = out_of_step(&spanish, &[&english, &portuguese, &french], Some(0)).expect("it's out of step");
        assert!((shift - 15_113).abs() <= 80, "{shift}");
        let mut fixed = spanish.clone();
        fixed.shift(shift);
        assert_eq!(out_of_step(&fixed, &[&english, &portuguese], Some(0)), None, "in step once moved");
        let late = out_of_step(&episode(3000, 13), &[&english, &portuguese], Some(0));
        assert!(late.is_some_and(|ms| (ms + 3000).abs() <= 80), "late ones too: {late:?}");
    }

    #[test]
    fn in_a_tie_the_original_language_is_right() {
        // Dragon Ball Super 78: Spanish and French 15 s early, English and Portuguese in step
        let (english, portuguese) = (episode(0, 50), episode(-80, 9));
        let (spanish, french) = (episode(-15_000, 13), episode(-14_960, 4));
        assert!(out_of_step(&spanish, &[&english, &portuguese, &french], Some(0)).is_some_and(|ms| (ms - 15_000).abs() <= 80));
        assert!(out_of_step(&french, &[&english, &portuguese, &spanish], Some(0)).is_some());
        assert_eq!(out_of_step(&english, &[&portuguese, &spanish, &french], None), None, "English isn't moved in a tie");
        assert_eq!(out_of_step(&portuguese, &[&english, &spanish, &french], Some(0)), None, "nor who's with it");
        assert_eq!(out_of_step(&spanish, &[&portuguese, &french, &episode(-80, 7)], None).map(|ms| ms / 1000), None, "two and two, and no English");
    }

    #[test]
    fn a_file_is_left_alone_unless_its_certain() {
        let (english, portuguese) = (episode(0, 50), episode(-80, 9));
        assert_eq!(out_of_step(&episode(40, 13), &[&english, &portuguese], Some(0)), None, "in step");
        assert_eq!(out_of_step(&episode(-600, 13), &[&english, &portuguese], Some(0)), None, "a style of timing, not a mistake");
        let spanish = episode(-15_000, 13);
        assert_eq!(out_of_step(&spanish, &[&english], Some(0)), None, "one against one: which is off?");
        assert_eq!(out_of_step(&english, &[&spanish, &episode(9000, 9)], None), None, "all three differ");
        let few = Track { cues: spanish.cues[..20].to_vec() };
        assert_eq!(out_of_step(&few, &[&english, &portuguese], Some(0)), None, "a few signs say too little");
        assert_eq!(out_of_step(&spanish, &[], None), None);
    }

    #[test]
    fn when_the_screen_changes_next() {
        let track = parse(ASS.as_bytes(), "ass").unwrap();
        let next = |ms: u64| track.next_change(Duration::from_millis(ms)).map(|at| at.as_millis());
        assert_eq!(next(0), Some(1500), "the first line comes up");
        assert_eq!(next(1500), Some(3000), "another joins it");
        assert_eq!(next(3500), Some(4000), "the first goes");
        assert_eq!(next(4000), Some(5000), "then the other");
        assert_eq!(next(5000), Some(6000));
        assert_eq!(next(4_000_000), None, "after the last there's nothing to wake for");
    }

    #[test]
    fn webvtt() {
        let vtt = "WEBVTT\n\nNOTE a note\n\n1\n00:00:01.000 --> 00:00:02.500\n<i>Hi</i> &amp; bye\nline two\n\n\
                   00:03.000 --> 00:04.000 line:10% align:center\nUp top\n\n00:00:05,000 --> 00:00:06.000\nComma\n";
        let track = parse(vtt.as_bytes(), "vtt").unwrap();
        assert_eq!(track.cues.len(), 3);
        assert_eq!(track.cues[0].text, "Hi & bye\nline two");
        assert_eq!(track.cues[0].end, Duration::from_millis(2500));
        assert!(track.cues[1].top);
        assert_eq!(track.cues[1].start, Duration::from_secs(3));
        assert_eq!(track.cues[2].start, Duration::from_secs(5));
    }

    #[test]
    fn a_file_that_isnt_subtitles_is_an_error() {
        assert!(parse(b"<html>Access denied</html>", "ass").is_err());
        assert!(parse(b"", "vtt").unwrap().cues.is_empty());
    }

    #[test]
    fn languages_the_font_draws() {
        for locale in ["en-US", "es-419", "pt-BR", "fr-FR", "de-DE", "it-IT", "ru-RU", "pl-PL", "tr-TR", "vi-VN"] {
            assert!(drawable(locale), "{locale}");
        }
        for locale in ["ar-SA", "hi-IN", "ta-IN", "te-IN", "th-TH", "zh-CN", "ja-JP", "ko-KR"] {
            assert!(!drawable(locale), "{locale}");
        }
    }
}
