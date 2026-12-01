//! Which elements may own a positioned `::before`/`::after` is one host answer per run
//! (Host::pseudo_owners): an element it rules out has no pseudo-element to read, and no answer
//! (`None`) rules out nothing.

mod support;

use glance_a11y::page::Page;
use glance_a11y::snapshot::NodeId;
use support::page;
use support::replay::ReplayHost;

#[test]
fn pseudo_owners_are_every_element_unless_the_host_proves_otherwise() {
    let (b, body) = page(None);
    let snap = b.build();
    let mut host = ReplayHost::new();
    assert!(
        Page::new(&snap, &mut host)
            .may_own_positioned_pseudo(body)
            .unwrap()
    );
    let mut owners = vec![true; snap.len()];
    owners[body.idx()] = false;
    host.pseudo_owners = Some(owners);
    let page = Page::new(&snap, &mut host);
    assert!(!page.may_own_positioned_pseudo(body).unwrap());
    assert!(page.may_own_positioned_pseudo(NodeId(0)).unwrap());
    drop(page);
    host.pseudo_owners = Some(vec![true]);
    assert!(
        Page::new(&snap, &mut host)
            .may_own_positioned_pseudo(body)
            .is_err()
    );
}
