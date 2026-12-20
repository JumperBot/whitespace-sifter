use crate::WhitespaceSifter;

#[test]
fn test_inplace_unicode_compatibility() {
    let mut input: String = "  a1❤️🌐🚀1a  ".to_owned();
    input.sift_inplace();
    let out: String = "a1❤️🌐🚀1a".to_owned();
    assert_eq!(input, out);
    let mut input: String = "  a1❤️🌐🚀1a  ".to_owned();
    input.sift_inplace_preserve_newlines();
    assert_eq!(input, out);
}

#[test]
fn test_inplace_sift() {
    let mut input: String = "a\r\n\n\t b".to_owned();
    input.sift_inplace();
    let out: String = "a\r\nb".to_owned();
    assert_eq!(input, out);
}

#[test]
fn test_inplace_sift_leading_whitespaces() {
    let mut input: String = "a\r\n\n\t b\r\n\r\n\r\n".to_owned();
    input.sift_inplace();
    let out: String = "a\r\nb".to_owned();
    assert_eq!(input, out);
    let mut input: String = "a\r\n\n\t b\t ".to_owned();
    input.sift_inplace();
    assert_eq!(input, out);
    let mut input: String = "a\r\n\n\t b\t \n".to_owned();
    input.sift_inplace();
    assert_eq!(input, out);
}

#[test]
fn test_inplace_sift_preserve_newlines() {
    let mut input: String = "a \r\n\n\t b".to_owned();
    input.sift_inplace_preserve_newlines();
    let out: String = "a\r\nb".to_owned();
    assert_eq!(input, out);
}

#[test]
fn test_inplace_sift_preserve_newlines_leading_whitespaces() {
    let mut input: String = "a \r\n\n\t b\r\n\r\n\r\n".to_owned();
    input.sift_inplace_preserve_newlines();
    let out: String = "a\r\nb".to_owned();
    assert_eq!(input, out);
    let mut input: String = "a \r\n\n\t b\t ".to_owned();
    input.sift_inplace_preserve_newlines();
    assert_eq!(input, out);
    let mut input: String = "a \r\n\n\t b\t \n".to_owned();
    input.sift_inplace_preserve_newlines();
    assert_eq!(input, out);
}

#[test]
fn test_inplace_sift_preserve_newlines_trim_end_for_false_positives() {
    let mut input: String = "a\rX".to_owned();
    input.sift_inplace_preserve_newlines();
    assert_eq!(input, "a\rX");
    let mut input: String = "ab\rX".to_owned();
    input.sift_inplace_preserve_newlines();
    assert_eq!(input, "ab\rX");
    let mut input: String = "a\r1".to_owned();
    input.sift_inplace_preserve_newlines();
    assert_eq!(input, "a\r1");
}

#[test]
fn test_inplace_all_blank_output() {
    let mut input: String = "".to_owned();
    input.sift_inplace();
    assert_eq!(&input, "");
    let mut input: String = "\n\r\n".to_owned();
    input.sift_inplace();
    assert_eq!(&input, "");
    let mut input: String = "\t ".to_owned();
    input.sift_inplace();
    assert_eq!(&input, "");
    let mut input: String = "".to_owned();
    input.sift_inplace_preserve_newlines();
    assert_eq!(&input, "");
    let mut input: String = "\n\r\n".to_owned();
    input.sift_inplace_preserve_newlines();
    assert_eq!(&input, "");
    let mut input: String = "\t ".to_owned();
    input.sift_inplace_preserve_newlines();
    assert_eq!(&input, "");
}

#[test]
fn test_inplace_docs() {
    let mut input: String =
        "1.. \n2..  \n\r\n\n3..   \n\n\n4..    \n\n\r\n\n\n5..     \n\n\n\n\n".to_owned();
    input.sift_inplace();
    assert_eq!(&input, "1.. 2.. 3.. 4.. 5..");

    let mut input: String =
        "1.. \n2..  \n\r\n3..   \n\n\n4..    \r\n\n\r\n\n5..     \n\n\n\n\n".to_owned();
    input.sift_inplace_preserve_newlines();
    assert_eq!(&input, "1..\n2..\n3..\n4..\r\n5..");
}
