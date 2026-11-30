//! Inheritance records (`Biber::Config::set_inheritance`,
//! `get_inheritance`, `is_inheritance_path`, Config.pm:1138-1184).
//!
//! biber keeps the inheritance relations of each type as an adjacency hash
//! `$CONFIG->{state}{crossref|xdata}{$source}{$target} = 1` (observable state)
//! and checks for loops with a breadth-first search (biber 2.23; 2.22's
//! record list and depth-first search were cubic, BB-110). The search here
//! skips re-added edges of a graph without loops, with the same results.

use crate::model::SectionState;
use serde_json::{Value as J, json};
use std::collections::{HashMap, HashSet};

/// The inheritance graph of one type (`crossref` or `xdata`).
pub struct InhGraph {
    kind: &'static str,
    edges: HashSet<(String, String)>,
    adj: HashMap<String, Vec<String>>,
    /// Whether a loop has been found (then every check searches).
    cyclic: bool,
    /// Whether the last `set_inheritance` added a new edge.
    last_new: bool,
}

impl InhGraph {
    /// The records of `kind` in `st.config_state`.
    pub fn load(st: &SectionState, kind: &'static str) -> Self {
        let mut g = InhGraph {
            kind,
            edges: HashSet::new(),
            adj: HashMap::new(),
            cyclic: false,
            last_new: false,
        };
        if let Some(J::Object(m)) = st.config_state.get(kind) {
            for (s, ts) in m {
                for t in ts.as_object().into_iter().flat_map(|o| o.keys()) {
                    g.add(s, t);
                }
            }
        }
        g
    }

    fn add(&mut self, s: &str, t: &str) -> bool {
        let new = self.edges.insert((s.to_string(), t.to_string()));
        if new {
            self.adj
                .entry(s.to_string())
                .or_default()
                .push(t.to_string());
        }
        new
    }

    /// `set_inheritance($type, $source, $target)`.
    pub fn set_inheritance(&mut self, st: &mut SectionState, s: &str, t: &str) {
        self.last_new = self.add(s, t);
        if !st.config_state.is_object() {
            st.config_state = json!({});
        }
        let recs = st
            .config_state
            .as_object_mut()
            .expect("object")
            .entry(self.kind)
            .or_insert_with(|| json!({}));
        if !recs.is_object() {
            *recs = json!({});
        }
        let ts = recs
            .as_object_mut()
            .expect("object")
            .entry(s)
            .or_insert_with(|| json!({}));
        if !ts.is_object() {
            *ts = json!({});
        }
        ts.as_object_mut()
            .expect("object")
            .insert(t.to_string(), J::from("1"));
    }

    /// `get_inheritance($type, $source, $target)`.
    pub fn get_inheritance(&self, s: &str, t: &str) -> bool {
        self.edges.contains(&(s.to_string(), t.to_string()))
    }

    /// `is_inheritance_path($type, $e1, $e2)`, called right after
    /// `set_inheritance($type, $e2, $e1)`: is there a path (of length one or
    /// more) from `e1` to `e2`? Re-adding an existing edge to a graph without
    /// loops cannot create one, so that case needs no search.
    pub fn is_path_after_set(&mut self, e1: &str, e2: &str) -> bool {
        if !self.last_new && !self.cyclic {
            return false;
        }
        let mut seen: HashSet<&str> = HashSet::new();
        let mut stack = vec![e1];
        let mut found = false;
        'outer: while let Some(n) = stack.pop() {
            if !seen.insert(n) {
                continue;
            }
            for t in self.adj.get(n).into_iter().flatten() {
                if t == e2 {
                    found = true;
                    break 'outer;
                }
                stack.push(t);
            }
        }
        if found {
            self.cyclic = true;
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// N children of a parent that has its own parent: biber 2.22's
    /// bookkeeping was cubic here (BB-110); this stays linear.
    #[test]
    fn crossref_cascade_is_linear() {
        let mut st = SectionState {
            config_state: json!({"crossref": {}}),
            ..Default::default()
        };
        let mut g = InhGraph::load(&st, "crossref");
        let n = 20_000;
        for i in 0..n {
            let c = format!("c{i}");
            assert!(!g.get_inheritance("p", &c));
            g.set_inheritance(&mut st, "p", &c);
            assert!(!g.is_path_after_set(&c, "p"));
            // cascade: the parent inherits from the grandparent again
            g.set_inheritance(&mut st, "g", "p");
            assert!(!g.is_path_after_set("p", "g"));
        }
        assert_eq!(
            st.config_state["crossref"]["p"].as_object().unwrap().len(),
            n
        );
        assert_eq!(st.config_state["crossref"]["g"]["p"], json!("1"));
        // A loop is found.
        g.set_inheritance(&mut st, "c7", "g");
        assert!(g.is_path_after_set("g", "c7"));
    }
}
