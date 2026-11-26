// mod line_comment;
/// mod doc_comment;
/* mod block_comment; /* mod nested_comment; */ mod after_nested; */

const S: &str = "mod string;";
const R: &str = r#"mod raw_string;"#;
const H: &str = r##"a "# mod raw_hashes; "##;
const C: char = '"';

fn pick<'a>(x: &'a str) -> &'a str {
    x
}

mod real;

fn main() {
    let _ = (S, R, H, C, pick("x"));
}
