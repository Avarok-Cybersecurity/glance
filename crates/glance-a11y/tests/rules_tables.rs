//! table-fake-caption, td-has-header, td-headers-attr, th-has-data-cells and the table facts
//! over hand-built snapshots (docs/spec/rules-structure-media-images.md).

mod support;

use glance_a11y::facts::data_table::is_data_table;
use glance_a11y::facts::tables::grid;
use glance_a11y::snapshot::NodeId;
use serde_json::json;
use support::rule_pages::check_page;
use support::{Builder, ReplayHost, page, with_page};

/// One cell: tag, attributes, text.
type Cell<'a> = (&'a str, &'a [(&'a str, &'a str)], &'a str);

fn table(b: &mut Builder, body: NodeId, attrs: &[(&str, &str)], rows: &[Vec<Cell<'_>>]) -> NodeId {
    let t = b.el(Some(body), "table", attrs);
    let tbody = b.el(Some(t), "tbody", &[]);
    for row in rows {
        let tr = b.el(Some(tbody), "tr", &[]);
        for &(tag, a, text) in row {
            let c = b.el(Some(tr), tag, a);
            if !text.is_empty() {
                b.text(c, text);
            }
        }
    }
    t
}

fn plain(r: usize, c: usize, cell: Cell<'static>) -> Vec<Vec<Cell<'static>>> {
    vec![vec![cell; c]; r]
}

const D: Cell<'static> = ("td", &[], "d");
const H: Cell<'static> = ("th", &[], "h");

fn data_table(attrs: &[(&str, &str)], rows: &[Vec<Cell<'_>>]) -> bool {
    let (mut b, body) = page(Some("en"));
    let t = table(&mut b, body, attrs, rows);
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    with_page(&snap, &mut host, |p| is_data_table(p, t).unwrap())
}

#[test]
fn data_table_heuristic() {
    assert!(!data_table(&[], &plain(3, 3, D)));
    assert!(!data_table(&[], &plain(4, 2, D)));
    assert!(data_table(&[], &plain(2, 5, D)));
    assert!(data_table(&[], &plain(3, 4, D)));
    assert!(!data_table(&[], &plain(1, 10, D)));
    assert!(data_table(&[], &plain(2, 2, H)));
    assert!(data_table(&[("border", "1")], &plain(2, 2, D)));
    assert!(!data_table(&[("border", "0")], &plain(2, 2, D)));
    assert!(data_table(&[("role", "grid")], &plain(2, 2, D)));
    assert!(!data_table(&[("role", "presentation")], &plain(4, 4, H)));
    let span: Cell<'static> = ("td", &[("colspan", "5")], "x");
    assert!(data_table(&[], &[vec![span], vec![D; 5]]));
    let ragged = [vec![D; 5], vec![D; 4]];
    assert!(!data_table(&[], &ragged));
}

#[test]
fn grid_spans() {
    let (mut b, body) = page(Some("en"));
    let wide: Cell<'static> = ("td", &[("colspan", "2")], "w");
    let tall: Cell<'static> = ("td", &[("rowspan", "2")], "t");
    let t = table(&mut b, body, &[], &[vec![wide, tall], vec![D, D]]);
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    let g = with_page(&snap, &mut host, |p| grid(p, t));
    assert_eq!(g.len(), 2);
    assert_eq!(g[0].len(), 3);
    assert_eq!(g[0][0], g[0][1]);
    assert_eq!(g[0][2], g[1][2]);
    assert!(g[1].iter().all(Option::is_some));
}

#[test]
fn table_fake_caption_cases() {
    let cap: Cell<'static> = ("th", &[("colspan", "2")], "Caption");
    let (r, n) = check_page("table-fake-caption", |b, body, _| {
        table(b, body, &[], &[vec![cap], vec![D, D]]);
    });
    assert_eq!((r.as_str(), n[0].ids()), ("failed", vec!["caption-faked"]));
    let (r, _) = check_page("table-fake-caption", |b, body, _| {
        table(b, body, &[], &[vec![H, H], vec![D, D]]);
    });
    assert_eq!(r, "passed");
    let (r, _) = check_page("table-fake-caption", |b, body, _| {
        table(b, body, &[], &[vec![H], vec![D]]);
    });
    assert_eq!(r, "passed");
    let (r, _) = check_page("table-fake-caption", |b, body, _| {
        table(b, body, &[], &plain(2, 2, D));
    });
    assert_eq!(r, "inapplicable");
}

#[test]
fn td_has_header_cases() {
    let (r, n) = check_page("td-has-header", |b, body, _| {
        table(b, body, &[("border", "1")], &plain(4, 4, D));
    });
    assert_eq!(r, "failed");
    assert_eq!(n[0].related("td-has-header"), 16);
    let mut rows = plain(4, 4, D);
    rows[0] = vec![H; 4];
    let (r, n) = check_page("td-has-header", |b, body, _| {
        table(b, body, &[], &rows);
    });
    assert_eq!((r.as_str(), n[0].related("td-has-header")), ("passed", 0));
    let mut rows = plain(4, 4, D);
    rows[1][1] = H;
    let (_, n) = check_page("td-has-header", |b, body, _| {
        table(b, body, &[], &rows);
    });
    assert_eq!(n[0].related("td-has-header"), 11);
    let row: Cell<'static> = ("th", &[("scope", "row")], "h");
    let (r, _) = check_page("td-has-header", |b, body, _| {
        table(b, body, &[], &vec![vec![row, D, D, D]; 4]);
    });
    assert_eq!(r, "passed");
    let (_, n) = check_page("td-has-header", |b, body, _| {
        table(
            b,
            body,
            &[],
            &[vec![row; 4], vec![D; 4], vec![D; 4], vec![D; 4]],
        );
    });
    assert_eq!(n[0].related("td-has-header"), 12);
    let (r, _) = check_page("td-has-header", |b, body, _| {
        table(b, body, &[("border", "1")], &plain(3, 3, D));
    });
    assert_eq!(r, "inapplicable");
}

#[test]
fn td_headers_attr_cases() {
    let key = |cells: Vec<Vec<Cell<'static>>>| {
        let (r, n) = check_page("td-headers-attr", |b, body, _| {
            table(b, body, &[], &cells);
        });
        (
            r,
            n[0].data("td-headers-attr"),
            n[0].related("td-headers-attr"),
        )
    };
    let hid: Cell<'static> = ("th", &[("id", "h")], "h");
    let tid: Cell<'static> = ("td", &[("id", "t")], "t");
    let to_h: Cell<'static> = ("td", &[("headers", "h")], "d");
    let to_t: Cell<'static> = ("td", &[("headers", "t")], "d");
    let to_x: Cell<'static> = ("td", &[("headers", "nope")], "d");
    let me: Cell<'static> = ("td", &[("id", "s"), ("headers", "s")], "d");
    let blank: Cell<'static> = ("td", &[("headers", " ")], "d");
    assert_eq!(key(vec![vec![hid], vec![to_h]]).0, "passed");
    let missing = json!({"messageKey": "cell-header-not-in-table"});
    assert_eq!(
        key(vec![vec![hid, tid], vec![to_t, to_x]]),
        ("failed".into(), missing, 1)
    );
    let not_th = json!({"messageKey": "cell-header-not-th"});
    assert_eq!(
        key(vec![vec![tid, D], vec![to_t, me]]),
        ("failed".into(), not_th.clone(), 1)
    );
    let own = json!({"messageKey": "header-refs-self"});
    assert_eq!(key(vec![vec![me]]), ("failed".into(), own, 1));
    let (r, _, related) = key(vec![vec![H], vec![blank]]);
    assert_eq!((r.as_str(), related), ("cantTell", 1));
    // A header is a cell whose role is columnheader or rowheader, whatever its tag (ACT a25f45
    // passed 3; black-box probes): `<td role=columnheader>` is one, `<th role=cell>` is not.
    let col: Cell<'static> = ("td", &[("id", "h"), ("role", "columnheader")], "h");
    assert_eq!(key(vec![vec![col], vec![to_h]]).0, "passed");
    let th_cell: Cell<'static> = ("th", &[("id", "h"), ("role", "cell")], "h");
    assert_eq!(key(vec![vec![th_cell], vec![to_h]]).1, not_th);
    // Only tables whose role is table, grid or treegrid (ACT a25f45 inapplicable 6).
    for (role, want) in [
        ("heading", "inapplicable"),
        ("region", "inapplicable"),
        ("grid", "failed"),
        ("foo", "failed"),
    ] {
        let (r, _) = check_page("td-headers-attr", |b, body, _| {
            table(b, body, &[("role", role)], &[vec![me]]);
        });
        assert_eq!(r, want, "role={role}");
    }
}

#[test]
fn th_has_data_cells_cases() {
    let verdict = |cells: Vec<Vec<Cell<'static>>>| {
        let (r, n) = check_page("th-has-data-cells", |b, body, _| {
            table(b, body, &[], &cells);
        });
        (r, n[0].related("th-has-data-cells"))
    };
    assert_eq!(verdict(vec![vec![H], vec![D]]), ("passed".into(), 0));
    assert_eq!(verdict(vec![vec![H, H]]), ("cantTell".into(), 1));
    assert_eq!(
        verdict(vec![vec![D, D], vec![H, H]]),
        ("cantTell".into(), 1)
    );
    let row: Cell<'static> = ("th", &[("scope", "row")], "h");
    assert_eq!(
        verdict(vec![vec![D, row], vec![D, D]]),
        ("cantTell".into(), 1)
    );
    let elsewhere: Cell<'static> = ("td", &[("headers", "x")], "d");
    let x: Cell<'static> = ("td", &[("id", "x")], "x");
    assert_eq!(verdict(vec![vec![H, x], vec![elsewhere, D]]).1, 0);
    let unresolved: Cell<'static> = ("td", &[("headers", "nope")], "d");
    assert_eq!(
        verdict(vec![vec![H], vec![unresolved]]),
        ("passed".into(), 0)
    );
    let linked: Cell<'static> = ("td", &[("headers", "y")], "d");
    let y: Cell<'static> = ("th", &[("id", "y")], "y");
    assert_eq!(
        verdict(vec![vec![D, D], vec![linked, y]]),
        ("passed".into(), 0)
    );
    assert_eq!(
        verdict(vec![vec![D, D], vec![D, y]]),
        ("cantTell".into(), 1)
    );
}
