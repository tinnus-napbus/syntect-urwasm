use std::collections::HashMap;
use std::ops::Range;
use std::sync::OnceLock;

use syntect::highlighting::{
    Color, HighlightState, Highlighter, RangedHighlightIterator, Style, Theme,
};
use syntect::parsing::{ParseState, ScopeStack, SyntaxReference, SyntaxSet};
use syntect::util::LinesWithEndings;
use two_face::theme::EmbeddedThemeName;

const MAGIC: &[u8; 4] = b"SYN1";
const ABI_VERSION: u32 = 1;
const HEADER_LEN: usize = 24;
const STYLE_LEN: usize = 20;
const RANGE_LEN: usize = 12;

const STATUS_OK: u16 = 0;
const STATUS_INVALID_LANGUAGE_UTF8: u16 = 1;
const STATUS_INVALID_SOURCE_UTF8: u16 = 2;
const STATUS_LANGUAGE_TOO_LONG: u16 = 3;
const STATUS_SOURCE_TOO_LONG: u16 = 4;
const STATUS_HIGHLIGHT_ERROR: u16 = 5;

const FLAG_RECOGNIZED_LANGUAGE: u16 = 1 << 0;
const FLAG_PLAIN_TEXT_FALLBACK: u16 = 1 << 1;
const FLAG_LONG_LINE_SKIPPED: u16 = 1 << 2;

const MAX_LANGUAGE_LEN: usize = 128;
const MAX_SOURCE_LEN: usize = 256 * 1024;
const MAX_LINE_LEN: usize = 64 * 1024;

struct Assets {
    syntaxes: SyntaxSet,
    hoon_syntaxes: SyntaxSet,
    light_theme: Theme,
    dark_theme: Theme,
}

static ASSETS: OnceLock<Assets> = OnceLock::new();

fn assets() -> &'static Assets {
    ASSETS.get_or_init(|| {
        let themes = two_face::theme::extra();
        Assets {
            syntaxes: two_face::syntax::extra_newlines(),
            hoon_syntaxes: syntect::dumps::from_uncompressed_data(include_bytes!(
                "../assets/hoon.packdump"
            ))
            .expect("valid Hoon syntax dump"),
            light_theme: themes.get(EmbeddedThemeName::CatppuccinLatte).clone(),
            dark_theme: themes.get(EmbeddedThemeName::CatppuccinMocha).clone(),
        }
    })
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
struct PairedStyle {
    light: Style,
    dark: Style,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct StyledRange {
    start: u32,
    end: u32,
    style: u32,
}

#[derive(Debug)]
struct Highlighted {
    flags: u16,
    syntax_name: String,
    styles: Vec<PairedStyle>,
    ranges: Vec<StyledRange>,
}

fn syntax_for_token<'a>(
    assets: &'a Assets,
    language: &str,
) -> (&'a SyntaxSet, &'a SyntaxReference, bool) {
    let token = language
        .trim()
        .split_ascii_whitespace()
        .next()
        .unwrap_or("")
        .trim_start_matches('.');

    if let Some(syntax) = assets.hoon_syntaxes.find_syntax_by_token(token) {
        return (&assets.hoon_syntaxes, syntax, true);
    }

    assets
        .syntaxes
        .find_syntax_by_token(token)
        .map(|syntax| (&assets.syntaxes, syntax, true))
        .unwrap_or_else(|| {
            (
                &assets.syntaxes,
                assets.syntaxes.find_syntax_plain_text(),
                false,
            )
        })
}

fn paired_spans(
    changes: &[(usize, syntect::parsing::ScopeStackOp)],
    line: &str,
    light_state: &mut HighlightState,
    dark_state: &mut HighlightState,
    light: &Highlighter<'_>,
    dark: &Highlighter<'_>,
) -> Result<Vec<(PairedStyle, Range<usize>)>, ()> {
    let light_spans: Vec<_> = RangedHighlightIterator::new(light_state, changes, line, light)
        .filter(|(_, _, range)| !range.is_empty())
        .collect();
    let dark_spans: Vec<_> = RangedHighlightIterator::new(dark_state, changes, line, dark)
        .filter(|(_, _, range)| !range.is_empty())
        .collect();

    if light_spans.len() != dark_spans.len() {
        return Err(());
    }

    light_spans
        .into_iter()
        .zip(dark_spans)
        .map(
            |((light_style, _, light_range), (dark_style, _, dark_range))| {
                if light_range != dark_range {
                    return Err(());
                }
                Ok((
                    PairedStyle {
                        light: light_style,
                        dark: dark_style,
                    },
                    light_range,
                ))
            },
        )
        .collect()
}

fn append_range(
    style: PairedStyle,
    start: usize,
    end: usize,
    style_ids: &mut HashMap<PairedStyle, u32>,
    styles: &mut Vec<PairedStyle>,
    ranges: &mut Vec<StyledRange>,
) {
    if start == end {
        return;
    }

    let style_id = *style_ids.entry(style).or_insert_with(|| {
        let id = styles.len() as u32;
        styles.push(style);
        id
    });

    if let Some(previous) = ranges.last_mut() {
        if previous.end == start as u32 && previous.style == style_id {
            previous.end = end as u32;
            return;
        }
    }

    ranges.push(StyledRange {
        start: start as u32,
        end: end as u32,
        style: style_id,
    });
}

fn highlight_source(language: &str, source: &str) -> Result<Highlighted, ()> {
    let assets = assets();
    let (syntaxes, syntax, recognized) = syntax_for_token(assets, language);
    let light = Highlighter::new(&assets.light_theme);
    let dark = Highlighter::new(&assets.dark_theme);
    let mut parser = ParseState::new(syntax);
    let mut light_state = HighlightState::new(&light, ScopeStack::new());
    let mut dark_state = HighlightState::new(&dark, ScopeStack::new());
    let default_style = PairedStyle {
        light: light.get_default(),
        dark: dark.get_default(),
    };
    let mut style_ids = HashMap::from([(default_style, 0)]);
    let mut styles = vec![default_style];
    let mut ranges = Vec::new();
    let mut offset = 0;
    let mut flags = if recognized {
        FLAG_RECOGNIZED_LANGUAGE
    } else {
        FLAG_PLAIN_TEXT_FALLBACK
    };

    for line in LinesWithEndings::from(source) {
        if line.len() > MAX_LINE_LEN {
            flags |= FLAG_LONG_LINE_SKIPPED;
            append_range(
                default_style,
                offset,
                offset + line.len(),
                &mut style_ids,
                &mut styles,
                &mut ranges,
            );
            parser = ParseState::new(syntax);
            light_state = HighlightState::new(&light, ScopeStack::new());
            dark_state = HighlightState::new(&dark, ScopeStack::new());
        } else {
            let changes = parser.parse_line(line, syntaxes).map_err(|_| ())?;
            for (style, range) in paired_spans(
                &changes,
                line,
                &mut light_state,
                &mut dark_state,
                &light,
                &dark,
            )? {
                append_range(
                    style,
                    offset + range.start,
                    offset + range.end,
                    &mut style_ids,
                    &mut styles,
                    &mut ranges,
                );
            }
        }
        offset += line.len();
    }

    Ok(Highlighted {
        flags,
        syntax_name: syntax.name.clone(),
        styles,
        ranges,
    })
}

fn push_u16(output: &mut Vec<u8>, value: u16) {
    output.extend_from_slice(&value.to_le_bytes());
}

fn push_u32(output: &mut Vec<u8>, value: u32) {
    output.extend_from_slice(&value.to_le_bytes());
}

fn push_color(output: &mut Vec<u8>, color: Color) {
    output.extend_from_slice(&[color.r, color.g, color.b, color.a]);
}

fn encode_response(status: u16, source_len: usize, highlighted: Option<Highlighted>) -> Vec<u8> {
    let (flags, syntax_name, styles, ranges) = match highlighted {
        Some(highlighted) => (
            highlighted.flags,
            highlighted.syntax_name,
            highlighted.styles,
            highlighted.ranges,
        ),
        None => (0, String::new(), Vec::new(), Vec::new()),
    };
    let name_len = syntax_name.len().min(u16::MAX as usize);
    let name_padding = (4 - (name_len % 4)) % 4;
    let mut output = Vec::with_capacity(
        HEADER_LEN + name_len + name_padding + styles.len() * STYLE_LEN + ranges.len() * RANGE_LEN,
    );

    output.extend_from_slice(MAGIC);
    push_u16(&mut output, status);
    push_u16(&mut output, flags);
    push_u32(&mut output, source_len as u32);
    push_u32(&mut output, styles.len() as u32);
    push_u32(&mut output, ranges.len() as u32);
    push_u16(&mut output, name_len as u16);
    push_u16(&mut output, 0);
    output.extend_from_slice(&syntax_name.as_bytes()[..name_len]);
    output.resize(output.len() + name_padding, 0);

    for style in styles {
        push_color(&mut output, style.light.foreground);
        push_color(&mut output, style.light.background);
        push_color(&mut output, style.dark.foreground);
        push_color(&mut output, style.dark.background);
        output.push(style.light.font_style.bits());
        output.push(style.dark.font_style.bits());
        push_u16(&mut output, 0);
    }

    for range in ranges {
        push_u32(&mut output, range.start);
        push_u32(&mut output, range.end);
        push_u32(&mut output, range.style);
    }

    output
}

fn process(language: &[u8], source: &[u8]) -> Vec<u8> {
    if language.len() > MAX_LANGUAGE_LEN {
        return encode_response(STATUS_LANGUAGE_TOO_LONG, source.len(), None);
    }
    if source.len() > MAX_SOURCE_LEN {
        return encode_response(STATUS_SOURCE_TOO_LONG, source.len(), None);
    }

    let language = match std::str::from_utf8(language) {
        Ok(language) => language,
        Err(_) => return encode_response(STATUS_INVALID_LANGUAGE_UTF8, source.len(), None),
    };
    let source = match std::str::from_utf8(source) {
        Ok(source) => source,
        Err(_) => return encode_response(STATUS_INVALID_SOURCE_UTF8, source.len(), None),
    };

    match highlight_source(language, source) {
        Ok(highlighted) => encode_response(STATUS_OK, source.len(), Some(highlighted)),
        Err(()) => encode_response(STATUS_HIGHLIGHT_ERROR, source.len(), None),
    }
}

#[no_mangle]
pub extern "C" fn abi_version() -> u32 {
    ABI_VERSION
}

#[no_mangle]
pub extern "C" fn alloc(length: u32) -> *mut u8 {
    let mut allocation = vec![0; length as usize].into_boxed_slice();
    let pointer = allocation.as_mut_ptr();
    std::mem::forget(allocation);
    pointer
}

/// # Safety
///
/// `pointer` and `length` must describe a buffer previously returned by `alloc`
/// or the packed result returned by `highlight`.
#[no_mangle]
pub unsafe extern "C" fn dealloc(pointer: *mut u8, length: u32) {
    if pointer.is_null() {
        return;
    }
    let slice = std::ptr::slice_from_raw_parts_mut(pointer, length as usize);
    drop(Box::from_raw(slice));
}

/// Returns the output pointer in the low 32 bits and its length in the high 32
/// bits. The caller owns that buffer and must release it with `dealloc`.
///
/// # Safety
///
/// Each non-empty input must point to a readable allocation of its stated size.
#[no_mangle]
pub unsafe extern "C" fn highlight(
    language_pointer: *const u8,
    language_length: u32,
    source_pointer: *const u8,
    source_length: u32,
) -> u64 {
    let language = if language_length == 0 {
        &[]
    } else if language_pointer.is_null() {
        return pack_output(encode_response(
            STATUS_INVALID_LANGUAGE_UTF8,
            source_length as usize,
            None,
        ));
    } else {
        std::slice::from_raw_parts(language_pointer, language_length as usize)
    };
    let source = if source_length == 0 {
        &[]
    } else if source_pointer.is_null() {
        return pack_output(encode_response(STATUS_INVALID_SOURCE_UTF8, 0, None));
    } else {
        std::slice::from_raw_parts(source_pointer, source_length as usize)
    };

    pack_output(process(language, source))
}

fn pack_output(output: Vec<u8>) -> u64 {
    let mut output = output.into_boxed_slice();
    let length = output.len() as u32;
    let pointer = output.as_mut_ptr() as usize as u32;
    std::mem::forget(output);
    ((length as u64) << 32) | pointer as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    fn u16_at(bytes: &[u8], offset: usize) -> u16 {
        u16::from_le_bytes(bytes[offset..offset + 2].try_into().unwrap())
    }

    fn u32_at(bytes: &[u8], offset: usize) -> u32 {
        u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap())
    }

    #[test]
    fn highlights_json_with_contiguous_ranges() {
        let source = br#"{"answer": true, "count": 42}
"#;
        let output = process(b"json", source);

        assert_eq!(&output[..4], MAGIC);
        assert_eq!(u16_at(&output, 4), STATUS_OK);
        assert_eq!(u16_at(&output, 6), FLAG_RECOGNIZED_LANGUAGE);
        assert_eq!(u32_at(&output, 8), source.len() as u32);
        assert!(u32_at(&output, 12) > 1);
        assert!(u32_at(&output, 16) > 1);

        let name_len = u16_at(&output, 20) as usize;
        let styles_offset = HEADER_LEN + name_len + (4 - name_len % 4) % 4;
        let ranges_offset = styles_offset + u32_at(&output, 12) as usize * STYLE_LEN;
        let range_count = u32_at(&output, 16) as usize;
        let mut expected_start = 0;
        for index in 0..range_count {
            let offset = ranges_offset + index * RANGE_LEN;
            let start = u32_at(&output, offset);
            let end = u32_at(&output, offset + 4);
            let style = u32_at(&output, offset + 8);
            assert_eq!(start, expected_start);
            assert!(end > start);
            assert!(style < u32_at(&output, 12));
            expected_start = end;
        }
        assert_eq!(expected_start, source.len() as u32);
    }

    #[test]
    fn unknown_language_falls_back_to_plain_text() {
        let output = process(b"definitely-not-a-language", b"some text");

        assert_eq!(u16_at(&output, 4), STATUS_OK);
        assert_eq!(u16_at(&output, 6), FLAG_PLAIN_TEXT_FALLBACK);
        assert_eq!(u32_at(&output, 16), 1);
    }

    #[test]
    fn recognizes_and_highlights_hoon() {
        let output = process(b"hoon", b"++  greet\n  |=  name=@t\n  \"hello\"\n");

        assert_eq!(u16_at(&output, 4), STATUS_OK);
        assert_eq!(u16_at(&output, 6), FLAG_RECOGNIZED_LANGUAGE);
        assert!(u32_at(&output, 12) > 1);
        assert!(u32_at(&output, 16) > 1);
    }

    #[test]
    fn rejects_invalid_utf8_and_oversized_input() {
        assert_eq!(
            u16_at(&process(&[0xff], b"source"), 4),
            STATUS_INVALID_LANGUAGE_UTF8
        );
        assert_eq!(
            u16_at(&process(b"json", &[0xff]), 4),
            STATUS_INVALID_SOURCE_UTF8
        );
        assert_eq!(
            u16_at(&process(b"json", &vec![b'x'; MAX_SOURCE_LEN + 1]), 4),
            STATUS_SOURCE_TOO_LONG
        );
    }
}
