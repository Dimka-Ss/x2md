use crate::support::assert_fixtures;
use x2md::FileFormat;

#[test]
fn all_fixtures() {
    assert_fixtures("csv", "input.csv", FileFormat::Csv);
}
