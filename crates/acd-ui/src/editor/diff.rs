//! "Diff-lite": which fields of the project differ from the preset it started from.
//! Computed once per edit (not per frame) from the JSON form of both projects.

use super::fields::format_sig;
use serde_json::Value;

#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    pub path: String,
    pub old: String,
    pub new: String,
}

fn show(v: Option<&Value>) -> String {
    match v {
        None => "(none)".into(),
        Some(Value::Null) => "(none)".into(),
        Some(Value::Number(n)) => n.as_f64().map_or(n.to_string(), format_sig),
        Some(Value::String(s)) => s.clone(),
        Some(o) => o.to_string(),
    }
}

fn name_of(v: &Value) -> Option<&str> {
    v.get("name").and_then(|n| n.as_str())
}

fn walk(a: Option<&Value>, b: Option<&Value>, path: &str, out: &mut Vec<Change>) {
    match (a, b) {
        (Some(Value::Object(x)), Some(Value::Object(y))) => {
            let mut keys: Vec<&String> = x
                .keys()
                .chain(y.keys().filter(|k| !x.contains_key(*k)))
                .collect();
            keys.sort();
            for k in keys {
                let p = if path.is_empty() {
                    k.clone()
                } else {
                    format!("{path}.{k}")
                };
                walk(x.get(k), y.get(k), &p, out);
            }
        }
        (Some(Value::Array(x)), Some(Value::Array(y))) => {
            let keyed = x.iter().chain(y.iter()).all(|v| name_of(v).is_some());
            if keyed {
                for v in y {
                    let n = name_of(v).unwrap();
                    let p = format!("{path}[{n}]");
                    match x.iter().find(|o| name_of(o) == Some(n)) {
                        Some(o) => walk(Some(o), Some(v), &p, out),
                        None => out.push(Change {
                            path: p,
                            old: "(absent)".into(),
                            new: "added".into(),
                        }),
                    }
                }
                for v in x {
                    let n = name_of(v).unwrap();
                    if !y.iter().any(|o| name_of(o) == Some(n)) {
                        out.push(Change {
                            path: format!("{path}[{n}]"),
                            old: "present".into(),
                            new: "removed".into(),
                        });
                    }
                }
                let ox: Vec<&str> = x
                    .iter()
                    .filter_map(name_of)
                    .filter(|n| y.iter().any(|o| name_of(o) == Some(*n)))
                    .collect();
                let oy: Vec<&str> = y
                    .iter()
                    .filter_map(name_of)
                    .filter(|n| x.iter().any(|o| name_of(o) == Some(*n)))
                    .collect();
                if ox != oy {
                    out.push(Change {
                        path: format!("{path} order"),
                        old: ox.join(", "),
                        new: oy.join(", "),
                    });
                }
            } else {
                for i in 0..x.len().max(y.len()) {
                    walk(x.get(i), y.get(i), &format!("{path}[{i}]"), out);
                }
            }
        }
        (Some(Value::Number(x)), Some(Value::Number(y))) => {
            let (p, q) = (
                x.as_f64().unwrap_or(f64::NAN),
                y.as_f64().unwrap_or(f64::NAN),
            );
            if (p - q).abs() > 1e-12 * p.abs().max(q.abs()) {
                out.push(Change {
                    path: path.into(),
                    old: show(a),
                    new: show(b),
                });
            }
        }
        (None, None) => {}
        (x, y) if x == y => {}
        // `enabled` is omitted from the file when true.
        (x, y) if path.ends_with(".enabled") => {
            let t = Value::Bool(true);
            let (x, y) = (x.unwrap_or(&t), y.unwrap_or(&t));
            if x != y {
                out.push(Change {
                    path: path.into(),
                    old: show(Some(x)),
                    new: show(Some(y)),
                });
            }
        }
        (x, y) => out.push(Change {
            path: path.into(),
            old: show(x),
            new: show(y),
        }),
    }
}

/// Changed paths with `old -> new` (values in SI), sorted by path.
pub fn diff(base: &Value, cur: &Value) -> Vec<Change> {
    let mut out = Vec::new();
    walk(Some(base), Some(cur), "", &mut out);
    out
}

pub fn to_json(p: &acd_core::Project) -> Value {
    serde_json::to_value(p).unwrap_or(Value::Null)
}

#[cfg(test)]
mod tests {
    use super::*;
    use acd_core::Project;

    fn p() -> Project {
        Project::from_toml(include_str!("../../../../examples/fighter.toml")).unwrap()
    }

    #[test]
    fn identical_projects_have_no_diff() {
        let j = to_json(&p());
        assert!(diff(&j, &j).is_empty());
    }

    #[test]
    fn reports_scalar_add_remove_and_reorder() {
        let a = p();
        let mut b = a.clone();
        b.aero.cd0 = 0.031;
        b.constraints[0].enabled = false;
        let removed = b.constraints.remove(1);
        b.constraints.swap(0, 1);
        let d = diff(&to_json(&a), &to_json(&b));
        let find = |s: &str| d.iter().find(|c| c.path.contains(s));
        let c = find("aero.cd0").unwrap();
        assert_eq!((c.old.as_str(), c.new.as_str()), ("0.02", "0.031"));
        assert!(d
            .iter()
            .any(|c| c.path.ends_with("enabled") && c.new == "false"));
        assert!(d
            .iter()
            .any(|c| c.path.contains(&removed.name) && c.new == "removed"));
        assert!(find("constraints order").is_some());
    }
}
