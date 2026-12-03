use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;

use crate::error::{AstroError, Result};
use crate::raw::reader::RawPixelData;
use astroraw_models::{FitsHeader, FitsValue};

/// FITS block size: 2880 bytes, 80 chars per record, 36 records per block.
const FITS_BLOCK_SIZE: usize = 2880;
const FITS_RECORD_SIZE: usize = 80;
const FITS_RECORDS_PER_BLOCK: usize = 36;

/// FITS header cards may only contain printable ASCII (0x20..=0x7E).
/// Common non-ASCII characters from user input (German umlauts, µ, °, Greek
/// filter names) are transliterated, anything else becomes '?'.
fn to_fits_ascii(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            ' '..='~' => out.push(ch),
            'ä' => out.push_str("ae"),
            'ö' => out.push_str("oe"),
            'ü' => out.push_str("ue"),
            'Ä' => out.push_str("Ae"),
            'Ö' => out.push_str("Oe"),
            'Ü' => out.push_str("Ue"),
            'ß' => out.push_str("ss"),
            'µ' | 'μ' => out.push('u'),
            '°' => out.push_str("deg"),
            'α' => out.push('a'),
            'β' => out.push('b'),
            'é' | 'è' | 'ê' => out.push('e'),
            'á' | 'à' | 'â' => out.push('a'),
            'ó' | 'ò' | 'ô' => out.push('o'),
            'í' | 'ì' | 'î' => out.push('i'),
            'ú' | 'ù' | 'û' => out.push('u'),
            'ñ' => out.push('n'),
            'ç' => out.push('c'),
            '\t' | '\n' | '\r' => out.push(' '),
            '″' | '“' | '”' | '„' => out.push('"'),
            '′' | '‘' | '’' => out.push('\''),
            '–' | '—' => out.push('-'),
            _ => out.push('?'),
        }
    }
    out
}

#[derive(Default)]
pub struct FitsWriter;

impl FitsWriter {
    pub fn new() -> Self {
        Self
    }

    pub fn write(&self, path: &Path, header: &FitsHeader, pixels: &RawPixelData) -> Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(AstroError::Io)?;
        }

        let file = File::create(path).map_err(AstroError::Io)?;
        let mut writer = BufWriter::new(file);

        self.write_header(&mut writer, header)?;
        self.write_data(&mut writer, pixels)?;

        writer.flush().map_err(AstroError::Io)?;
        Ok(())
    }

    fn write_header<W: Write>(&self, writer: &mut W, header: &FitsHeader) -> Result<()> {
        let mut records: Vec<[u8; FITS_RECORD_SIZE]> = Vec::new();

        for rec in &header.records {
            records.push(self.format_record(rec)?);
        }

        // END card
        let mut end_card = [b' '; FITS_RECORD_SIZE];
        end_card[..3].copy_from_slice(b"END");
        records.push(end_card);

        // Pad to block boundary
        while !records.len().is_multiple_of(FITS_RECORDS_PER_BLOCK) {
            records.push([b' '; FITS_RECORD_SIZE]);
        }

        for record in &records {
            writer.write_all(record).map_err(AstroError::Io)?;
        }

        Ok(())
    }

    fn format_record(
        &self,
        rec: &astroraw_models::FitsHeaderRecord,
    ) -> Result<[u8; FITS_RECORD_SIZE]> {
        let mut card = [b' '; FITS_RECORD_SIZE];

        let kw = rec.keyword.as_bytes();
        let kw_len = kw.len().min(8);
        card[..kw_len].copy_from_slice(&kw[..kw_len]);

        // COMMENT / HISTORY / BLANK // value fills rest of card
        if matches!(rec.keyword.as_str(), "COMMENT" | "HISTORY" | "CONTINUE") {
            if let FitsValue::Str(ref s) = rec.value {
                let s = to_fits_ascii(s);
                let s_bytes = s.as_bytes();
                let copy_len = s_bytes.len().min(FITS_RECORD_SIZE - 8);
                card[8..8 + copy_len].copy_from_slice(&s_bytes[..copy_len]);
            }
            return Ok(card);
        }

        // Standard value indicator
        card[8] = b'=';
        card[9] = b' ';

        // String values need special layout: '..value..'   / comment
        if let FitsValue::Str(s) = &rec.value {
            // Max string content: 68 chars (card[10..78], leaving room for two quotes)
            // Single quotes inside a value are written as two quotes (FITS standard).
            let max_str = 68usize;
            let mut content = to_fits_ascii(s).replace('\'', "''");
            if content.len() > max_str {
                content.truncate(max_str);
                // Never leave a dangling half of an escaped quote pair
                if content.ends_with('\'') && !content.ends_with("''") {
                    content.pop();
                }
            }
            let content_bytes = content.as_bytes();
            let content_len = content_bytes.len();

            card[10] = b'\'';
            card[11..11 + content_len].copy_from_slice(content_bytes);
            card[11 + content_len] = b'\'';

            // Comment after closing quote // must start at col 32+ and fit in card
            let comment_start = (11 + content_len + 1).clamp(32, FITS_RECORD_SIZE - 2);
            if let Some(ref comment) = rec.comment {
                if comment_start + 2 < FITS_RECORD_SIZE {
                    card[comment_start] = b'/';
                    card[comment_start + 1] = b' ';
                    let comment = to_fits_ascii(comment);
                    let c_bytes = comment.as_bytes();
                    let c_len = c_bytes.len().min(FITS_RECORD_SIZE - comment_start - 2);
                    card[comment_start + 2..comment_start + 2 + c_len]
                        .copy_from_slice(&c_bytes[..c_len]);
                }
            }
            return Ok(card);
        }

        // Numeric / bool values // right-justified in columns 11-30
        let value_str = match &rec.value {
            FitsValue::Bool(b) => format!("{:>20}", if *b { "T" } else { "F" }),
            FitsValue::Int(i) => format!("{:>20}", i),
            FitsValue::Float(f) => format!("{:>20.6E}", f),
            FitsValue::Str(_) => unreachable!(),
        };

        let val_bytes = value_str.as_bytes();
        let val_len = val_bytes.len().min(20);
        card[10..10 + val_len].copy_from_slice(&val_bytes[..val_len]);

        // Comment at col 32
        if let Some(ref comment) = rec.comment {
            card[30] = b' ';
            card[31] = b'/';
            card[32] = b' ';
            let comment = to_fits_ascii(comment);
            let c_bytes = comment.as_bytes();
            let c_len = c_bytes.len().min(FITS_RECORD_SIZE - 33);
            card[33..33 + c_len].copy_from_slice(&c_bytes[..c_len]);
        }

        Ok(card)
    }

    fn write_data<W: Write>(&self, writer: &mut W, pixels: &RawPixelData) -> Result<()> {
        let total_pixels = (pixels.width * pixels.height) as usize;
        let mut bytes_written = 0usize;

        // FITS stores big-endian 16-bit integers, with BZERO=32768 for unsigned mapping.
        // For now we write raw u16 as signed i16 big-endian (BITPIX=16 means signed).
        for &px in &pixels.data[..total_pixels.min(pixels.data.len())] {
            let signed = px as i16;
            let be = signed.to_be_bytes();
            writer.write_all(&be).map_err(AstroError::Io)?;
            bytes_written += 2;
        }

        // Pad data block to 2880-byte boundary
        let remainder = bytes_written % FITS_BLOCK_SIZE;
        if remainder != 0 {
            let padding = FITS_BLOCK_SIZE - remainder;
            let zeros = vec![0u8; padding];
            writer.write_all(&zeros).map_err(AstroError::Io)?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use astroraw_models::FitsHeaderRecord;

    fn card(keyword: &str, value: FitsValue, comment: Option<&str>) -> String {
        let rec = FitsHeaderRecord {
            keyword: keyword.into(),
            value,
            comment: comment.map(String::from),
        };
        let bytes = FitsWriter::new().format_record(&rec).unwrap();
        String::from_utf8(bytes.to_vec()).expect("card must be valid UTF-8")
    }

    fn assert_fits_ascii(c: &str) {
        assert_eq!(c.len(), FITS_RECORD_SIZE);
        assert!(
            c.bytes().all(|b| (0x20..=0x7E).contains(&b)),
            "non-ASCII byte in card: {c:?}"
        );
    }

    #[test]
    fn comment_with_micro_sign_is_ascii() {
        let c = card("XPIXSZ", FitsValue::Float(4.3), Some("Pixel width [µm]"));
        assert_fits_ascii(&c);
        assert!(c.contains("[um]"), "{c}");
    }

    #[test]
    fn umlauts_in_values_are_transliterated() {
        let c = card(
            "SITENAME",
            FitsValue::Str("Gartensternwarte Köln, Straße".into()),
            Some("Site"),
        );
        assert_fits_ascii(&c);
        assert!(c.contains("'Gartensternwarte Koeln, Strasse'"), "{c}");
    }

    #[test]
    fn long_non_ascii_value_does_not_panic() {
        let long = "ä".repeat(60); // 120 bytes, char boundary at odd offsets
        let c = card("OBJECT", FitsValue::Str(long), None);
        assert_fits_ascii(&c);
    }

    #[test]
    fn single_quotes_are_doubled() {
        let c = card("OBJECT", FitsValue::Str("Barnard's Loop".into()), None);
        assert_fits_ascii(&c);
        assert!(c.starts_with("OBJECT  = 'Barnard''s Loop'"), "{c}");
    }

    #[test]
    fn history_is_ascii() {
        let c = card("HISTORY", FitsValue::Str("Hα-Filter, 10 °C".into()), None);
        assert_fits_ascii(&c);
        assert!(c.contains("Ha-Filter, 10 degC"), "{c}");
    }
}
