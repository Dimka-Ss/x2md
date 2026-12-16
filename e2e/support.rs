use std::{fs, path::Path};
use x2md::{FileFormat, Ocr, OcrMode, convert};

pub fn assert_fixtures(directory: &str, input_name: &str, format: FileFormat) {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("e2e/fixtures")
        .join(directory);
    let entries = fs::read_dir(&directory).unwrap_or_else(|error| {
        panic!(
            "Could not list fixtures in {}: {error}",
            directory.display()
        )
    });
    let mut cases = Vec::new();
    for entry in entries {
        let entry = entry.unwrap_or_else(|error| {
            panic!(
                "Could not read fixture entry in {}: {error}",
                directory.display()
            )
        });
        let path = entry.path();
        let file_type = entry.file_type().unwrap_or_else(|error| {
            panic!(
                "Could not inspect fixture entry {}: {error}",
                path.display()
            )
        });
        if file_type.is_dir() {
            cases.push(path);
        }
    }
    assert!(!cases.is_empty(), "No fixtures in {}", directory.display());
    cases.sort_unstable();
    for case in cases {
        assert_golden(case.join(input_name), format);
    }
}

fn assert_golden(input: impl AsRef<Path>, format: FileFormat) {
    let input = input.as_ref();
    let reference = input.with_file_name("expected.md");
    let expected = fs::read_to_string(&reference).unwrap_or_else(|error| {
        panic!(
            "Could not read Markdown reference {}: {error}",
            reference.display()
        )
    });
    let document = convert(
        input,
        format,
        Ocr {
            mode: OcrMode::Off,
            ..Ocr::default()
        },
    )
    .unwrap_or_else(|error| panic!("Could not convert {}: {error}", input.display()));
    let actual = input.with_file_name("actual.md");
    fs::write(&actual, &document.markdown).unwrap_or_else(|error| {
        panic!(
            "Could not write Markdown output {}: {error}",
            actual.display()
        )
    });
    assert_eq!(
        document.markdown,
        expected,
        "Markdown differs for {}; actual output: {}",
        input.display(),
        actual.display()
    );
}

mod tests {
    use super::*;

    #[test]
    fn compares_complete_utf8_text_without_changing_whitespace() {
        let directory = tempfile::tempdir().unwrap();
        let input = directory.path().join("input.txt");
        let text = "Русский **text**.  \r\n\r\nEnd.\r\n";
        fs::write(&input, text).unwrap();
        fs::write(directory.path().join("expected.md"), text).unwrap();

        assert_golden(input, FileFormat::Txt);

        assert_eq!(
            fs::read(directory.path().join("actual.md")).unwrap(),
            text.as_bytes()
        );
    }

    #[test]
    #[should_panic(expected = "Markdown differs for")]
    fn rejects_a_reference_with_different_whitespace() {
        let directory = tempfile::tempdir().unwrap();
        let input = directory.path().join("input.txt");
        fs::write(&input, "Text.  \r\n").unwrap();
        fs::write(directory.path().join("expected.md"), "Text.\n").unwrap();

        assert_golden(input, FileFormat::Txt);
    }

    #[test]
    #[should_panic(expected = "Could not convert")]
    fn fails_when_the_input_is_missing() {
        let directory = tempfile::tempdir().unwrap();
        fs::write(directory.path().join("expected.md"), "Text.\n").unwrap();

        assert_golden(directory.path().join("missing.txt"), FileFormat::Txt);
    }

    #[test]
    #[should_panic(expected = "Could not read Markdown reference")]
    fn fails_when_the_reference_is_missing() {
        let directory = tempfile::tempdir().unwrap();
        let input = directory.path().join("input.txt");
        fs::write(&input, "Text.\n").unwrap();

        assert_golden(input, FileFormat::Txt);
    }
}
