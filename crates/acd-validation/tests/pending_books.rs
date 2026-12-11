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

pending!(raymer_ch5_constraint_diagram_example, "Raymer 6th ed. ch. 5 (T/W and W/S sizing) worked example");
pending!(raymer_ch6_takeoff_weight_sizing_example, "Raymer 6th ed. ch. 6 (initial sizing) worked example");
pending!(raymer_table_3_1_empty_weight_fractions, "Raymer 6th ed. ch. 3 / 6 empty-weight fraction regression example");
pending!(nicolai_ch4_constraint_analysis_example, "Nicolai & Carichner Vol. 1, ch. 4 constraint analysis example");
pending!(nicolai_ch3_weight_sizing_example, "Nicolai & Carichner Vol. 1, ch. 3 weight sizing example");
pending!(roskam_part1_ch2_takeoff_weight_example, "Roskam Part I ch. 2 takeoff-weight sizing examples (twin propeller, jet transport, fighter)");
pending!(roskam_part1_ch3_performance_sizing_examples, "Roskam Part I ch. 3 performance-constraint sizing (stall, takeoff, climb, cruise, landing)");
pending!(roskam_part7_milspec_requirements, "Roskam Part VII mil-spec (MIL-F-8785C) requirement tables");
pending!(torenbeek_ch9_constraint_example, "Torenbeek 2013 ch. 9 worked numbers (none printed in the readable text; check the 1976 Synthesis book)");
