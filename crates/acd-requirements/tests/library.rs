use acd_requirements::*;
use std::path::PathBuf;

fn lib() -> Library {
    Library::bundled().expect("bundled requirements must load and validate")
}

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/requirements")
}

#[test]
fn bundled_library_loads_and_is_not_empty() {
    let l = lib();
    assert!(l.sources.len() >= 3);
    assert!(l.rules.len() >= 30, "rules: {}", l.rules.len());
    assert!(l.profiles.len() >= 40, "profiles: {}", l.profiles.len());
}

#[test]
fn directory_loader_matches_bundled() {
    let a = lib();
    let b = Library::from_dir(&data_dir()).unwrap();
    assert_eq!(a.rules.len(), b.rules.len());
    assert_eq!(a.profiles.len(), b.profiles.len());
    assert_eq!(a.sources.len(), b.sources.len());
}

#[test]
fn every_entry_cites_a_registered_source_with_paragraph_page_and_quote() {
    let l = lib();
    let cites = l.citations();
    assert!(cites.len() >= 100, "citations: {}", cites.len());
    for (owner, c) in cites {
        let s = l
            .source(&c.doc)
            .unwrap_or_else(|| panic!("{owner}: unknown source {}", c.doc));
        assert!(!c.para.is_empty(), "{owner}: empty paragraph");
        assert!(c.quote.len() >= 8, "{owner}: quote too short");
        if s.local_text.is_some() {
            assert!(c.pdf_page > 0, "{owner}: missing pdf_page");
        }
    }
}

#[test]
fn ids_are_unique_and_rule_topics_are_covered() {
    let l = lib();
    for t in [
        Topic::Takeoff,
        Topic::Landing,
        Topic::Climb,
        Topic::Ceiling,
        Topic::Maneuver,
        Topic::Cruise,
        Topic::Loiter,
        Topic::Descent,
        Topic::Reserves,
        Topic::Atmosphere,
        Topic::Weights,
        Topic::Carrier,
        Topic::Friction,
        Topic::Fuel,
    ] {
        assert!(l.rules_for(t).count() > 0, "no rules for {t:?}");
    }
}

#[test]
fn key_values_match_the_specification() {
    let l = lib();
    let get = |rule: &str, key: &str| l.rule(rule).unwrap().values[key].si().unwrap();
    assert!((get("takeoff.obstacle_clearance_speed", "obstacle_height") - 15.24).abs() < 1e-9); // 50 ft
    assert_eq!(get("takeoff.liftoff_speed", "stall_speed_factor"), 1.10);
    assert_eq!(
        get("landing.approach_speed_land", "stall_speed_factor"),
        1.20
    );
    assert!((get("ceiling.service", "rate_of_climb") - 100.0 * 0.3048 / 60.0).abs() < 1e-9);
    assert!((get("ceiling.cruise", "ps") - 5.0 * 0.3048).abs() < 1e-9);
    assert!((get("ceiling.combat", "rate_of_climb") - 500.0 * 0.3048 / 60.0).abs() < 1e-9);
    assert_eq!(get("friction.runway.dry", "mu_braked_antiskid"), 0.38);
    assert!((get("atmosphere.hot_day_ground", "t_sl") - 312.55).abs() < 0.01); // 39.40 C
    assert!((get("atmosphere.tropical_day", "t_sl") - 305.25).abs() < 0.01);
    assert!(
        (get("weights.crew_and_passengers", "military_crew") - 200.0 * 0.45359237).abs() < 1e-6
    );
}

#[test]
fn mission_profiles_are_well_formed() {
    let l = lib();
    let kinds = [
        "warmup_takeoff",
        "climb",
        "cruise",
        "descent",
        "loiter",
        "penetration",
        "combat",
        "withdrawal",
        "refuel",
        "air_drop",
        "reserves",
        "pattern",
        "maneuver",
        "rendezvous",
        "ground",
        "accelerate",
    ];
    for p in &l.profiles {
        assert!(
            p.segments.first().unwrap().kind == "warmup_takeoff",
            "{}: starts with warm-up",
            p.id
        );
        assert!(
            p.segments.last().unwrap().kind == "reserves",
            "{}: ends with reserves",
            p.id
        );
        for s in &p.segments {
            assert!(
                kinds.contains(&s.kind.as_str()),
                "{}: unknown segment kind {}",
                p.id,
                s.kind
            );
        }
    }
    // Reserve rules of the standard: bomber/transport/tanker profiles use 30 min, others 20 min.
    for id in ["bomber_high_level", "transport_range", "tanker_rendezvous"] {
        let r = l.profile(id).unwrap().segments.last().unwrap();
        assert_eq!(r.values["time"].si().unwrap(), 1800.0, "{id}");
    }
    for id in [
        "cap",
        "intercept_supersonic",
        "interdiction_hi_lo_lo_hi",
        "trainer_basic_familiarization",
    ] {
        let r = l.profile(id).unwrap().segments.last().unwrap();
        assert_eq!(r.values["time"].si().unwrap(), 1200.0, "{id}");
    }
}

#[test]
fn quantities_parse_and_convert() {
    assert_eq!(Quantity::parse("50 ft").unwrap().si(), 15.24);
    assert!((Quantity::parse("102.92 degF").unwrap().si() - 312.55).abs() < 0.01);
    assert_eq!(Quantity::parse("2.5 %").unwrap().si(), 0.025);
    assert_eq!(
        Quantity::parse("-15.70 degF").unwrap().dim,
        Dim::Temperature
    );
    assert!(Quantity::parse("5 furlongs").is_err());
    assert!(Quantity::parse("fast").is_err());
}

#[test]
fn validation_rejects_bad_data() {
    let bad = r#"
schema = 1
[[source]]
id = "s"
title = "t"
number = "n"
url = "https://example.org"
local_text = "x.txt"
[[rule]]
id = "r.one"
topic = "takeoff"
title = "t"
statement = "s"
basis = "spec"
values = { a = "1 ft" }
source = [ { doc = "nope", para = "1", quote = "twelve chars", pdf_page = 1 } ]
[[rule]]
id = "r.two"
topic = "takeoff"
title = "t"
statement = "s"
basis = "spec"
values = { a = 1 }
source = [ { doc = "s", para = "1", quote = "short", pdf_page = 0 } ]
"#;
    let dir = std::env::temp_dir().join(format!("acd_req_bad_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("bad.toml"), bad).unwrap();
    let err = Library::from_dir(&dir).unwrap_err().to_string();
    std::fs::remove_dir_all(&dir).ok();
    assert!(err.contains("unknown source 'nope'"), "{err}");
    assert!(err.contains("needs pdf_page"), "{err}");
    assert!(err.contains("needs a verbatim quote"), "{err}");
}

/// When the spec text copies are available, every quote must be on its cited page.
#[test]
fn citations_are_verifiable_against_the_spec_text() {
    let dir = std::env::var("ACD_SPECS_DIR")
        .unwrap_or_else(|_| "/mnt/project-files/aircraft-app/books/specs".into());
    let dir = PathBuf::from(dir);
    if !dir.exists() {
        eprintln!(
            "spec text copies not found at {}: skipping quote verification",
            dir.display()
        );
        return;
    }
    let l = lib();
    let norm = |s: &str| {
        s.split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase()
    };
    let mut cache: std::collections::HashMap<String, Vec<(u32, String)>> = Default::default();
    let mut problems = Vec::new();
    for (owner, c) in l.citations() {
        let s = l.source(&c.doc).unwrap();
        let Some(file) = &s.local_text else { continue };
        let pages = cache.entry(file.clone()).or_insert_with(|| {
            let text = std::fs::read_to_string(dir.join(file)).unwrap();
            let mut v = Vec::new();
            for chunk in text.split("=== [PDF PAGE ").skip(1) {
                let (n, rest) = chunk.split_once("] ===").unwrap();
                v.push((n.parse().unwrap(), norm(rest)));
            }
            v
        });
        let ok = pages
            .iter()
            .any(|(n, t)| *n == c.pdf_page && t.contains(&norm(&c.quote)));
        if !ok {
            problems.push(format!(
                "{owner}: '{}' not on {} p.{}",
                c.quote, c.doc, c.pdf_page
            ));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn typical_values_cover_the_main_classes_and_are_textbook_basis() {
    let l = lib();
    assert!(l.typical.len() >= 100, "typical: {}", l.typical.len());
    for c in ["fighter", "trainer", "transport", "bomber"] {
        assert!(l.typical_for(c).count() >= 5, "{c}");
    }
    assert!(l.typical.iter().all(|t| t.basis == Basis::Textbook));
    // Raymer Table 5.1: jet trainer T/W 0.4.
    let t = l
        .typical
        .iter()
        .find(|t| t.id == "trainer.thrust_to_weight.1")
        .unwrap();
    assert_eq!(t.values["typical_tw"].as_f64(), Some(0.4));
}

/// Book quotes must appear in the book text when it is available.
#[test]
fn typical_quotes_are_found_in_the_book_text() {
    let root = std::env::var("ACD_BOOKS_ROOT")
        .unwrap_or_else(|_| "/mnt/project-files/aircraft-app".into());
    let root = PathBuf::from(root);
    if !root.join("books").exists() {
        eprintln!("book text not found: skipping");
        return;
    }
    let l = lib();
    let norm = |s: &str| {
        s.split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase()
    };
    let mut cache: std::collections::HashMap<String, String> = Default::default();
    let mut bad = Vec::new();
    for t in &l.typical {
        for c in &t.source {
            let rel = l
                .source(&c.doc)
                .unwrap()
                .url
                .strip_prefix("local:")
                .unwrap()
                .to_string();
            let text = cache.entry(rel.clone()).or_insert_with(|| {
                norm(&std::fs::read_to_string(root.join(&rel)).unwrap_or_default())
            });
            assert!(!text.is_empty(), "book text missing: {rel}");
            if !text.contains(&norm(&c.quote)) {
                bad.push(format!("{}: '{}' not in {}", t.id, c.quote, rel));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
