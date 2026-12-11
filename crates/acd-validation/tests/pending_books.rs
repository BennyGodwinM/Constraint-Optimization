//! Worked examples that need book pages the Drive connector cannot yet deliver (downloads are
//! capped at 10 MB and text extraction stops at page 80). Each stub names the chapter to read;
//! replace the body with the book's numbers and remove `#[ignore]` when the text is available.
//! Run `cargo test -p acd-validation -- --ignored` to list what is still pending.

macro_rules! pending {
    ($name:ident, $what:literal) => {
        #[test]
        #[ignore = $what]
        fn $name() {
            unimplemented!($what);
        }
    };
}

pending!(
    roskam_part7_milspec_requirements,
    "Roskam Part VII mil-spec (MIL-F-8785C) requirement tables"
);
