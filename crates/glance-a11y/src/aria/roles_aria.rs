//! WAI-ARIA 1.2 roles and the accepted ARIA 1.3-draft roles (`comment`, `image`, `mark`,
//! `sectionfooter`, `sectionheader`, `suggestion`, `text`), sorted by name. Categories follow
//! WAI-ARIA 1.2 §5.3 (live-region roles report `structure`); supported attributes and flags
//! follow rules-aria-tables-roles.md and concepts-aria-tables.md, deviations included.

use super::role_info::RoleType::{Composite, Landmark, Structure, Widget, Window};
use super::role_info::{DEPR, NFC, NP, PRES, RoleInfo, row};

const AD: &str = "aria-activedescendant";
const AC: &str = "aria-autocomplete";
const CH: &str = "aria-checked";
const CC: &str = "aria-colcount";
const CI: &str = "aria-colindex";
const CS: &str = "aria-colspan";
const EX: &str = "aria-expanded";
const LV: &str = "aria-level";
const MD: &str = "aria-modal";
const ML: &str = "aria-multiline";
const MS: &str = "aria-multiselectable";
const OR: &str = "aria-orientation";
const PH: &str = "aria-placeholder";
const PS: &str = "aria-posinset";
const PR: &str = "aria-pressed";
const RO: &str = "aria-readonly";
const RQ: &str = "aria-required";
const RC: &str = "aria-rowcount";
const RI: &str = "aria-rowindex";
const RS: &str = "aria-rowspan";
const SE: &str = "aria-selected";
const SS: &str = "aria-setsize";
const SO: &str = "aria-sort";
const VX: &str = "aria-valuemax";
const VN: &str = "aria-valuemin";
const VW: &str = "aria-valuenow";
const VT: &str = "aria-valuetext";

pub(crate) const ROLES: &[RoleInfo] = &[
    row("alert", Structure, 0, &[EX]),
    row("alertdialog", Window, 0, &[EX, MD]),
    row("application", Structure, 0, &[AD, EX]),
    row("article", Structure, 0, &[EX, PS, SS]),
    row("banner", Landmark, 0, &[EX]),
    row("blockquote", Structure, 0, &[]),
    row("button", Widget, NFC | PRES, &[EX, PR]),
    row("caption", Structure, NP, &[]),
    row("cell", Structure, NFC, &[CI, CS, EX, RI, RS]),
    row("checkbox", Widget, NFC | PRES, &[CH, EX, RO, RQ]),
    row("code", Structure, NP, &[]),
    row(
        "columnheader",
        Structure,
        NFC,
        &[CI, CS, EX, RO, RQ, RI, RS, SE, SO],
    ),
    row("combobox", Composite, 0, &[AD, AC, EX, OR, RO, RQ]),
    row("comment", Structure, 0, &[LV, PS, SS]),
    row("complementary", Landmark, 0, &[EX]),
    row("contentinfo", Landmark, 0, &[EX]),
    row("definition", Structure, 0, &[EX]),
    row("deletion", Structure, NP, &[]),
    row("dialog", Window, 0, &[EX, MD]),
    row("directory", Structure, NFC | DEPR, &[EX]),
    row("document", Structure, 0, &[EX]),
    row("emphasis", Structure, NP, &[]),
    row("feed", Structure, 0, &[EX]),
    row("figure", Structure, NFC, &[EX]),
    row("form", Landmark, 0, &[EX]),
    row("grid", Composite, 0, &[AD, CC, EX, LV, MS, RO, RC]),
    row("gridcell", Widget, NFC, &[CI, CS, EX, RO, RQ, RI, RS, SE]),
    row("group", Structure, 0, &[AD, EX]),
    row("heading", Structure, NFC, &[EX, LV]),
    row("image", Structure, PRES, &[EX]),
    row("img", Structure, PRES, &[EX]),
    row("insertion", Structure, NP, &[]),
    row("link", Widget, NFC, &[EX]),
    row("list", Structure, 0, &[EX]),
    row("listbox", Composite, 0, &[AD, EX, MS, OR, RO, RQ]),
    row("listitem", Structure, NFC, &[EX, LV, PS, SS]),
    row("log", Structure, 0, &[EX]),
    row("main", Landmark, 0, &[EX]),
    row("mark", Structure, NP, &[]),
    row("marquee", Structure, 0, &[EX]),
    row("math", Structure, PRES, &[EX]),
    row("menu", Composite, 0, &[AD, EX, OR]),
    row("menubar", Composite, 0, &[AD, EX, OR]),
    row("menuitem", Widget, NFC, &[EX, PS, SS]),
    row(
        "menuitemcheckbox",
        Widget,
        NFC | PRES,
        &[CH, EX, PS, RO, SS],
    ),
    row("menuitemradio", Widget, NFC | PRES, &[CH, EX, PS, RO, SS]),
    row("meter", Structure, PRES, &[VX, VN, VW, VT]),
    row("navigation", Landmark, 0, &[EX]),
    row("none", Structure, NP, &[]),
    row("note", Structure, 0, &[EX]),
    row("option", Widget, NFC | PRES, &[CH, PS, SE, SS]),
    row("paragraph", Structure, NP, &[]),
    row("presentation", Structure, NP, &[]),
    row("progressbar", Widget, PRES, &[EX, VX, VN, VW, VT]),
    row("radio", Widget, NFC | PRES, &[CH, PS, RQ, SS]),
    row("radiogroup", Composite, 0, &[AD, EX, OR, RO, RQ]),
    row("region", Landmark, 0, &[EX]),
    row("row", Structure, NFC, &[AD, CI, EX, LV, PS, RI, SE, SS]),
    row("rowgroup", Structure, NFC, &[]),
    row(
        "rowheader",
        Structure,
        NFC,
        &[CI, CS, EX, RO, RQ, RI, RS, SE, SO],
    ),
    row("scrollbar", Widget, PRES, &[OR, VX, VN, VW, VT]),
    row("search", Landmark, 0, &[EX]),
    row("searchbox", Widget, 0, &[AD, AC, ML, PH, RO, RQ]),
    row("sectionfooter", Structure, 0, &[]),
    row("sectionheader", Structure, 0, &[]),
    row("separator", Structure, PRES, &[OR, VX, VN, VW, VT]),
    row("slider", Widget, PRES, &[OR, RO, RQ, VX, VN, VW, VT]),
    row("spinbutton", Widget, 0, &[AD, RO, RQ, VX, VN, VW, VT]),
    row("status", Structure, 0, &[EX]),
    row("strong", Structure, NP, &[]),
    row("subscript", Structure, NP, &[]),
    row("suggestion", Structure, NP, &[]),
    row("superscript", Structure, NP, &[]),
    row("switch", Widget, NFC | PRES, &[CH, EX, RO, RQ]),
    row("tab", Widget, NFC | PRES, &[EX, PS, SE, SS]),
    row("table", Structure, NFC, &[CC, EX, RC]),
    row("tablist", Composite, 0, &[AD, EX, LV, MS, OR]),
    row("tabpanel", Widget, 0, &[EX]),
    row("term", Structure, NFC, &[EX]),
    row("text", Structure, NFC, &[]),
    row("textbox", Widget, 0, &[AD, AC, ML, PH, RO, RQ]),
    row("time", Structure, 0, &[]),
    row("timer", Structure, 0, &[EX]),
    row("toolbar", Structure, 0, &[AD, EX, OR]),
    row("tooltip", Structure, NFC, &[EX]),
    row("tree", Composite, 0, &[AD, EX, MS, OR, RQ]),
    row(
        "treegrid",
        Composite,
        0,
        &[AD, CC, EX, LV, MS, OR, RO, RQ, RC],
    ),
    row("treeitem", Widget, NFC, &[CH, EX, LV, PS, SE, SS]),
];
