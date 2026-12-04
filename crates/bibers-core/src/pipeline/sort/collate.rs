//! `Biber::sort_list` (Biber.pm:4269): collation keys and the stable
//! multi-key sort, and `Biber::UCollate` (biber's collator constructor with
//! its own tailorings).
//!
//! biber makes one collator for the list's locale and one per other sort-set
//! `locale` (unless `--sortlocale` is given, which overrides sort-set
//! locales). Before computing a key it sets the column's `level` and
//! `upper_before_lower` on the (shared) collator with `->change()`, and it
//! caches keys per column and value. The collators are stateful, so each
//! collator object's state is tracked: a column whose `level` is undefined
//! keeps the level an earlier column set (unreachable with biber's default
//! `collate_options`, which always define `level`).

use super::{Ctx, list_sorting_template};
use crate::biber_error;
use crate::info;
use crate::log::Fatal;
use crate::model::SectionState;
use crate::perlish::{looks_like_number, numify, truthy};
use serde_json::Value as J;
use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;
use ucollate::{CollateOptions, Collator};

/// A sort key cell.
#[derive(Clone, Debug)]
/// One column of a list's sort data schema.
struct SchemaCol {
    int: bool,
    desc: bool,
    strspec: bool,
}

/// The UCA sort key of `v` in string column `i` (`$strkey` in biber's
/// `sort_list`), cached per column: `->change()` only runs on a cache miss.
/// `None` for a column the template has no sort set for.
fn str_key<'v>(
    objs: &mut [CObj],
    colls: &mut Collators,
    cols: &[StrCol],
    cache: &mut [HashMap<&'v str, Rc<[u8]>>],
    i: usize,
    v: &'v str,
) -> Result<Option<Rc<[u8]>>, String> {
    let Some(col) = cols.get(i) else {
        return Ok(None);
    };
    if let Some(hit) = cache[i].get(v) {
        return Ok(Some(Rc::clone(hit)));
    }
    let o = &mut objs[col.obj];
    if let Some(l) = col.level {
        o.level = l;
    }
    o.ubl = col.ubl;
    let c = colls.get(o.locale.as_deref(), o.level, o.ubl)?;
    let kb: Rc<[u8]> = c.sort_key(v).into();
    cache[i].insert(v, Rc::clone(&kb));
    Ok(Some(kb))
}

enum Cell {
    Int(i64),
    /// A collation key.
    Str(Rc<[u8]>),
    /// A column the sorting template has no sort set for.
    Undef,
}

/// The value as a Perl `int` sort key: `looks_like_number ? SvIV : 2e9`.
fn int_key(v: &str) -> i64 {
    if !looks_like_number(v) {
        return 2_000_000_000;
    }
    let f = numify(v);
    if f.is_nan() {
        0
    } else if f >= i64::MAX as f64 {
        i64::MAX
    } else if f <= i64::MIN as f64 {
        i64::MIN
    } else {
        f.trunc() as i64
    }
}

/// `%BIBER_TAILORINGS` / `Biber::UCollate::biber_tailoring` (UCollate.pm):
/// the `entry` definitions of biber's own tailoring for `locale`, if
/// Unicode::Collate::Locale has none. `opts` are the options the collator is
/// created with (its `entry` is ignored).
pub fn biber_tailoring(locale: Option<&str>, opts: &CollateOptions) -> Option<String> {
    let locale = locale.filter(|l| truthy(Some(l)))?;
    let lang: String = locale
        .to_lowercase()
        .chars()
        .take_while(char::is_ascii_lowercase)
        .collect();
    // Western Frisian, CLDR "fy" (&I<<y<<<Y): y sorts as i, and after it
    // when words are otherwise equal.
    if lang != "fy" {
        return None;
    }
    let root_opts = CollateOptions {
        entry: None,
        ..opts.clone()
    };
    let root = Collator::new(Some(locale), &root_opts).ok()?;
    if root.locale() != "default" {
        return None;
    }
    let view = root.view_sort_key("i");
    let i: String = view
        .strip_prefix('[')?
        .chars()
        .take_while(|c| c.is_ascii_hexdigit() && !c.is_ascii_lowercase())
        .collect();
    if i.is_empty() {
        return None;
    }
    Some(format!(
        "0079 ; [.{i}.0021.0002] # y\n0059 ; [.{i}.0021.0008] # Y\n"
    ))
}

/// `Biber::UCollate->new_sortinit($locale)`: the level 1 collator for
/// sortinit hashes, with biber's tailoring for the locale.
pub fn new_sortinit(locale: Option<&str>) -> Result<Collator, ucollate::Error> {
    let mut o = CollateOptions::biber_sortinit();
    o.entry = biber_tailoring(locale, &o);
    Collator::new(locale, &o)
}

/// A collator object of `sort_list` and the state `->change()` left it in.
struct CObj {
    /// The locale it was created with.
    locale: Option<String>,
    level: u8,
    ubl: bool,
}

/// How `Biber::UCollate->new` creates collators, shared by the list's
/// collator and the per-locale ones.
struct Collators {
    /// `collate_options` as `->change()` gets them, for the override INFO
    /// lines.
    opts: BTreeMap<String, String>,
    /// `-c locale=…`, which beats every other locale setting.
    c_locale: Option<String>,
    /// `-c table=…`, ignored when a locale is set.
    table: Option<String>,
    /// The options (creation-only ones included), without biber's tailoring.
    base: CollateOptions,
    /// Collators per (locale, level, upper_before_lower).
    built: HashMap<(Option<String>, u8, bool), Rc<Collator>>,
}

impl Collators {
    /// `Biber::UCollate->new($thislocale, %collopts)`: the collator object
    /// with its INFO lines, and whether it has a tailoring (`is_tailored`).
    fn create(
        &mut self,
        thislocale: Option<&str>,
        level: u8,
        ubl: bool,
        infos: &mut Vec<String>,
    ) -> Result<(CObj, bool), String> {
        let locale = match (&self.c_locale, thislocale) {
            (Some(c), _) if truthy(Some(c)) => Some(c.clone()),
            (_, Some(t)) if truthy(Some(t)) => {
                if let Some(tb) = self.table.as_deref().filter(|t| truthy(Some(t))) {
                    infos.push(format!(
                        "Ignoring collation table '{tb}' as locale is set ({t})"
                    ));
                }
                Some(t.to_string())
            }
            (c, _) => c.clone(),
        };
        let c = self.get(locale.as_deref(), level, ubl)?;
        let tailored =
            c.locale() != "default" || biber_tailoring(locale.as_deref(), &self.base).is_some();
        infos.extend(self.override_infos(locale.as_deref()));
        Ok((CObj { locale, level, ubl }, tailored))
    }

    fn get(&mut self, locale: Option<&str>, level: u8, ubl: bool) -> Result<Rc<Collator>, String> {
        let k = (locale.map(str::to_string), level, ubl);
        if let Some(c) = self.built.get(&k) {
            return Ok(Rc::clone(c));
        }
        let mut o = self.base.clone();
        if let Some(t) = biber_tailoring(locale, &o) {
            o.entry = Some(t + o.entry.as_deref().unwrap_or(""));
        }
        o.level = Some(level);
        o.upper_before_lower = Some(ubl);
        let c = Rc::new(Collator::new(locale, &o).map_err(|e| e.to_string())?);
        self.built.insert(k, Rc::clone(&c));
        Ok(c)
    }

    /// biber's INFO lines when `Biber::UCollate->new` overrides options the
    /// locale tailoring sets (UCollate.pm), in sorted key order.
    fn override_infos(&self, locale: Option<&str>) -> Vec<String> {
        let Ok(fresh) = Collator::new(locale, &CollateOptions::default()) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for (k, v) in &self.opts {
            if let Some(old) = fresh.option_value(k)
                && &old != v
            {
                out.push(format!(
                    "Overriding locale '{}' defaults '{k} = {old}' with '{k} = {v}'",
                    locale.unwrap_or("")
                ));
            }
        }
        out
    }
}

/// A string column: its collator object and the options set on it with
/// `->change()` before each key is computed.
struct StrCol {
    obj: usize,
    /// `undef` when neither the column nor the global options set it.
    level: Option<u8>,
    ubl: bool,
}

/// Perl's `int` of a level value, clamped to the valid levels.
fn perl_level(s: &str) -> u8 {
    (numify(s).trunc() as i64).clamp(1, 4) as u8
}

/// `Biber::sort_list` (Biber.pm:4269), for the data list `st.datalists[list]`.
pub fn sort_list(ctx: &mut Ctx, st: &mut SectionState, list: usize) -> Result<(), Fatal> {
    let dl = &st.datalists[list];
    let keys: Vec<String> = dl.keys.clone().unwrap_or_default();
    let lstn = dl.sortingtemplatename.clone();
    let ltype = dl.type_.clone();
    let lname = dl.name.clone();
    let tmpl = list_sorting_template(ctx.cfg, dl);

    // Locale: biber --sortlocale > template locale > global sortlocale.
    let tlocale = tmpl
        .and_then(|t| t.locale.as_deref())
        .filter(|l| truthy(Some(l)))
        .map(str::to_string)
        .or_else(|| {
            ctx.cfg
                .blx
                .global("sortlocale")
                .and_then(|v| v.as_str())
                .map(str::to_string)
        });
    let llocale = crate::config::locale::locale2bcp47(tlocale.as_deref()).map(str::to_string);
    let biber_sortlocale = ctx
        .cfg
        .biber
        .sortlocale()
        .filter(|l| truthy(Some(l)))
        .map(str::to_string);
    let thislocale = biber_sortlocale.clone().or(llocale);

    if ctx.cfg.biber.is_true("fastsort") && !std::mem::replace(&mut ctx.run.fastsort_warned, true) {
        ctx.log
            .biber_warn("fastsort option no longer required/supported, defaulting to UCA");
    }

    // A copy of `collate_options`, with this sort's level and
    // upper_before_lower.
    let sortcase = ctx.cfg.biber.get_str("sortcase").unwrap_or("").to_string();
    let sortupper = ctx.cfg.biber.get_str("sortupper").unwrap_or("").to_string();
    let mut collopts = ctx.cfg.biber.collate_options().cloned().unwrap_or_default();
    if !truthy(Some(&sortcase)) {
        collopts.insert("level".into(), "2".into());
    }
    collopts.insert("upper_before_lower".into(), sortupper.clone());

    // The options as `Biber::UCollate->new` applies them.
    let c_locale = collopts.get("locale").cloned();
    let mut opts = collopts.clone();
    opts.remove("locale");
    let table = opts.remove("table");
    if let Some(alt) = opts.remove("alternate")
        && truthy(Some(&alt))
    {
        opts.insert("variable".into(), alt);
    }
    let mut base = CollateOptions::default();
    for (k, v) in &opts {
        let r = match k.as_str() {
            // Constructor-only options are applied at construction (DC-008).
            "entry" => {
                base.entry = Some(v.clone());
                Ok(())
            }
            _ => base.set_perl(k, Some(v)),
        };
        match r {
            Ok(()) => {}
            // A creation-only option bibers' collator doesn't implement (DC-008)
            Err(e @ ucollate::Error::ChangeNotAllowed(_)) => {
                return biber_error!(ctx.log, "Invalid collation option '{k}': {e}");
            }
            Err(e) => return biber_error!(ctx.log, "Invalid collation options: {e}"),
        }
    }
    let level0 = opts.get("level").map(|l| perl_level(l));
    let ubl0 = truthy(Some(&sortupper));
    let mut colls = Collators {
        opts,
        c_locale,
        table,
        base,
        built: HashMap::new(),
    };

    let mut infos = Vec::new();
    let mut objs: Vec<CObj> = Vec::new();
    let (main, tailored) =
        match colls.create(thislocale.as_deref(), level0.unwrap_or(4), ubl0, &mut infos) {
            Ok(c) => c,
            Err(e) => return biber_error!(ctx.log, "Invalid collation options: {e}"),
        };
    objs.push(main);
    for i in infos.drain(..) {
        info!(ctx.log, "{i}");
    }
    info!(
        ctx.log,
        "Sorting list '{lname}' of type '{ltype}' with template '{lstn}' and locale '{}'",
        thislocale.as_deref().unwrap_or("")
    );
    if !tailored {
        info!(
            ctx.log,
            "No sort tailoring available for locale '{}'",
            thislocale.as_deref().unwrap_or("")
        );
    }

    // The list's sort data schema per column: int, descending, and whether a
    // numeric column has a second, string, key for its non-numeric values
    // (`strspec`, biber 2.24).
    let schema: Vec<SchemaCol> = match dl.slots.get("sortdataschema") {
        Some(J::Array(a)) => a
            .iter()
            .map(|c| SchemaCol {
                int: c.get("int").is_some(),
                desc: c
                    .get("spec")
                    .and_then(J::as_str)
                    .is_some_and(|s| s.starts_with('-')),
                strspec: c.get("strspec").is_some(),
            })
            .collect(),
        _ => Vec::new(),
    };

    // The collator and the collation options of each sort set.
    let gsortcase = numify(&sortcase);
    let gsortupper = numify(&sortupper);
    let mut localeobjs: HashMap<String, usize> = HashMap::new();
    let mut cols: Vec<StrCol> = Vec::new();
    for pass in tmpl.iter().flat_map(|t| t.spec.iter()) {
        let mut obj = 0;
        if let Some(sl) = crate::config::locale::locale2bcp47(pass.opts.locale.as_deref())
            && Some(sl) != thislocale.as_deref()
            && biber_sortlocale.is_none()
        {
            obj = match localeobjs.get(sl) {
                Some(&o) => o,
                None => {
                    let (o, _) = match colls.create(Some(sl), level0.unwrap_or(4), ubl0, &mut infos)
                    {
                        Ok(c) => c,
                        Err(e) => return biber_error!(ctx.log, "Invalid collation options: {e}"),
                    };
                    for i in infos.drain(..) {
                        info!(ctx.log, "{i}");
                    }
                    objs.push(o);
                    localeobjs.insert(sl.to_string(), objs.len() - 1);
                    objs.len() - 1
                }
            };
        }
        let mut level = level0;
        let mut ubl = ubl0;
        if let Some(sc) = pass.opts.sortcase.as_deref()
            && numify(sc) != gsortcase
        {
            level = Some(if truthy(Some(sc)) { 4 } else { 2 });
        }
        if let Some(su) = pass.opts.sortupper.as_deref()
            && numify(su) != gsortupper
        {
            ubl = truthy(Some(su));
        }
        cols.push(StrCol { obj, level, ubl });
    }

    // Key extraction, in biber's order (keys in list order, columns in
    // order), with a cache per column: `->change()` only runs for a key
    // that is not in the cache.
    let sortdata = dl.sortdata.as_ref();
    let mut cache: Vec<HashMap<&str, Rc<[u8]>>> = (0..cols.len()).map(|_| HashMap::new()).collect();
    let mut rows: Vec<Vec<Cell>> = Vec::with_capacity(keys.len());
    for k in &keys {
        let obj: &[compact_str::CompactString] =
            sortdata.and_then(|m| m.get(k)).map_or(&[], |d| &d.obj[..]);
        let mut row = Vec::with_capacity(obj.len());
        for (i, v) in obj.iter().enumerate() {
            let sc = schema.get(i);
            if sc.is_some_and(|c| c.int) {
                row.push(Cell::Int(int_key(v)));
                if sc.is_some_and(|c| c.strspec) {
                    // `'' if looks_like_number`, else the value's UCA key
                    row.push(if looks_like_number(v) {
                        Cell::Str(Rc::from(&[][..]))
                    } else {
                        match str_key(&mut objs, &mut colls, &cols, &mut cache, i, v) {
                            Ok(Some(k)) => Cell::Str(k),
                            Ok(None) => Cell::Undef,
                            Err(e) => {
                                return biber_error!(ctx.log, "Invalid collation options: {e}");
                            }
                        }
                    });
                }
                continue;
            }
            row.push(
                match str_key(&mut objs, &mut colls, &cols, &mut cache, i, v) {
                    Ok(Some(k)) => Cell::Str(k),
                    Ok(None) => Cell::Undef,
                    Err(e) => return biber_error!(ctx.log, "Invalid collation options: {e}"),
                },
            );
        }
        rows.push(row);
    }

    // Sort::Key multikeysorter: stable, lexicographic over the keys (a column
    // with `strspec` contributes two).
    let desc: Vec<bool> = schema
        .iter()
        .flat_map(|c| std::iter::repeat_n(c.desc, if c.int && c.strspec { 2 } else { 1 }))
        .chain(std::iter::repeat(false))
        .take(rows.iter().map(Vec::len).max().unwrap_or(0))
        .collect();
    let mut idx: Vec<usize> = (0..keys.len()).collect();
    idx.sort_by(|&a, &b| {
        for (i, (x, y)) in rows[a].iter().zip(rows[b].iter()).enumerate() {
            let o = match (x, y) {
                (Cell::Int(p), Cell::Int(q)) => p.cmp(q),
                (Cell::Str(p), Cell::Str(q)) => p.cmp(q),
                (Cell::Str(p), Cell::Undef) => p[..].cmp(&[]),
                (Cell::Undef, Cell::Str(q)) => [][..].cmp(&q[..]),
                _ => Ordering::Equal,
            };
            let o = if desc[i] { o.reverse() } else { o };
            if o != Ordering::Equal {
                return o;
            }
        }
        rows[a].len().cmp(&rows[b].len())
    });
    let sorted: Vec<String> = idx.into_iter().map(|i| keys[i].clone()).collect();
    st.datalists[list].keys = Some(sorted);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn int_keys() {
        assert_eq!(int_key("1995"), 1995);
        assert_eq!(int_key("-50"), -50);
        assert_eq!(int_key("1.5"), 1);
        assert_eq!(int_key(""), 2_000_000_000);
        assert_eq!(int_key("mm"), 2_000_000_000);
    }

    #[test]
    fn frisian_tailoring() {
        let t = biber_tailoring(Some("fy-NL"), &CollateOptions::default()).unwrap();
        assert!(t.starts_with("0079 ; [."));
        assert!(biber_tailoring(Some("de-DE"), &CollateOptions::default()).is_none());
        let c = new_sortinit(Some("fy")).unwrap();
        assert_eq!(c.sort_key("y"), c.sort_key("i"));
    }
}
