//! TXT end-to-end cases.

use crate::support::assert_golden;
use x2md::FileFormat;

#[test]
fn bilingual_workshop_notes() {
    assert_golden("txt/bilingual-workshop-notes/input.txt", FileFormat::Txt);
}

#[test]
fn dynamic_programming_intro_en() {
    assert_golden(
        "txt/dynamic-programming-intro-en/input.txt",
        FileFormat::Txt,
    );
}

#[test]
fn dynamic_programming_intro_ru() {
    assert_golden(
        "txt/dynamic-programming-intro-ru/input.txt",
        FileFormat::Txt,
    );
}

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
