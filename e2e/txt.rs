//! TXT end-to-end cases.

use crate::support::assert_golden;
use x2md::FileFormat;

#[test]
fn english_notes() {
    assert_golden("txt/english-notes/input.txt", FileFormat::Txt);
}

#[test]
fn russian_instructions() {
    assert_golden("txt/russian-instructions/input.txt", FileFormat::Txt);
}

#[test]
fn technical_notes() {
    assert_golden("txt/technical-notes/input.txt", FileFormat::Txt);
}
