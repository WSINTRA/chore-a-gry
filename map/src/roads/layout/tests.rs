//! Tests of `roads::layout`: reading `network.txt`, the district generators and the plots laid
//! along the frontages, on a small town written here and on the real one.
use super::*;

#[test]
fn a_quoted_name_is_one_word_and_points_are_pairs() {
    assert_eq!(words(r#"road main "High Street" oneway"#), ["road", "main", "High Street", "oneway"]);
    assert_eq!(words(r#"place pub "The Ship Launch"  -183,-611"#), ["place", "pub", "The Ship Launch", "-183,-611"]);
    assert_eq!(words(r#"road lane """#), ["road", "lane", ""]);
    assert_eq!(pt("-40.5, 12"), Some([-40.5, 12.0]));
    assert_eq!(pt("40"), None);
    assert_eq!(pt("a,1"), None);
}

/// A line the reader cannot use is an error that names the line; comments and continuation
/// lines are not counted as lines of their own.
#[test]
fn a_bad_line_is_named_by_its_number() {
    let road = "road main \"A\" : 0,0 300,0\n";
    let err = |extra: &str| build(&format!("{road}# a comment\n{extra}")).err().unwrap_or_else(|| panic!("\"{extra}\" was accepted"));
    for (line, what) in [
        ("lorry main \"B\" : 0,0 10,0", "unknown keyword 'lorry'"),
        ("road motorway \"B\" : 0,0 10,0", "unknown class of road"),
        ("road main \"B\" : 0,0", "needs at least 2 points"),
        ("road main \"B\" : 0,0 10;0", "bad point '10;0'"),
        ("junction tollbooth 0,0", "junction is roundabout, mini or signals"),
        ("district suburbs \"B\" : 0,0 10,0 10,10", "unknown district pattern"),
        ("district closes \"B\" size : 0,0 10,0 10,10", "district options are key=value"),
        ("coast : 0,10 0,0", "the coast runs from north to south"),
        ("place pub \"The Nowhere\"", "a place needs a point"),
    ] {
        let e = err(line);
        assert!(e.starts_with("network.txt line 3: ") && e.contains(what), "{line}: {e}");
    }
    // a line carried on over the next one is still the line it started on
    let e = err("district closes \"B\" size\n  : 0,0 10,0 10,10");
    assert!(e.starts_with("network.txt line 3: "), "{e}");
    assert_eq!(build("# nothing\n").err().as_deref(), Some("network.txt: no roads"));
}

/// A small town written here: two roads crossing at lights, a district of terraces beside
/// them and a church. (Written out in the country west of Skelby, as the lanes are laid over
/// the whole map whatever the file says. Found on the way: with a park and a pub added to these
/// lines, the authored roads and the district's streets all drop out of the network; that is
/// how the code is, not what this test pins.)
const TOWN: &str = r#"
road main "Long Road" : -2600,0 -2300,0 -2000,0
road street "Short Lane" : -2300,-300 -2300,0 -2300,300
junction signals -2300,0
district terraces "Little Terraces" angle=0 : -2580,20 -2320,20 -2320,280 -2580,280
place church "St Test's" -2450,-60
"#;

#[test]
fn a_small_town_is_laid_out_from_a_few_lines() {
    let net = build(TOWN).unwrap();
    let l = &net.layout;
    assert_eq!((l.districts.len(), l.areas.len(), l.places.len()), (1, 0, 1));
    assert!(net.names.iter().any(|n| n == "Long Road") && net.names.iter().any(|n| n == "Short Lane"));
    // the crossing is the junction the file asks for
    let j = net.nearest_node(-2300.0, 0.0, 5.0).expect("a node at the crossing");
    assert!(net.nodes[j as usize].kind == NodeKind::Signals && net.nodes[j as usize].out.len() == 4);
    // the church faces Long Road (north of it is +z) and stands back from it, clear of it
    let church = l.place("St Test").unwrap();
    assert!((church.face[0]).abs() < 1e-3 && (church.face[1] - 1.0).abs() < 1e-3, "{:?}", church.face);
    for c in site_corners(church) {
        if let Some(h) = net.nearest(c[0], c[1], 60.0) {
            assert!(h.d > net.edges[h.edge as usize].class.corridor(), "a corner of the church's site is in the road");
        }
    }
    let front = [church.x + church.face[0] * church.half, church.z + church.face[1] * church.half];
    assert!(net.nearest(front[0], front[1], 30.0).is_some(), "the church's front is not on a road");
    // the district is built: plots along its streets, terraces, inside it, none on another
    let ours: Vec<&Plot> = net.plots.iter().filter(|p| p.district == 0).collect();
    assert!(ours.len() > 20, "{} plots", ours.len());
    assert!(ours.iter().all(|p| matches!(p.kind, PlotKind::Terrace | PlotKind::Shop)));
    for p in &ours {
        assert!(l.districts[0].contains(p.centre()), "a plot outside its district at {:?}", p.centre());
    }
    for (i, a) in ours.iter().enumerate() {
        for b in &ours[i + 1..] {
            assert!(!overlap(&a.corners(), &b.corners()), "plots overlap at {:?} and {:?}", a.centre(), b.centre());
        }
    }
    // and the same every time
    let again = build(TOWN).unwrap();
    assert_eq!(net.plots.len(), again.plots.len());
    assert!(net.plots.iter().zip(&again.plots).all(|(a, b)| (a.x, a.z, a.w, a.d) == (b.x, b.z, b.w, b.d)));
    assert_eq!((net.nodes.len(), net.edges.len(), net.blocks.len()), (again.nodes.len(), again.edges.len(), again.blocks.len()));
}

/// The real town: every place with a site faces a road that its front is on; every plot is on the frontage of a road that is there, and stands in the
/// district it is counted in. (Not pinned, as the town is not so: that a site is clear of
/// the streets of the district round it. Skelby Post Office's reaches Dorman Street and The
/// Miners Arms stands across School Lane; the site is cleared of the authored roads only.)
#[test]
fn the_towns_places_and_plots_keep_to_their_ground() {
    let net = crate::roads::net();
    let l = &net.layout;
    for pl in l.places.iter().filter(|p| p.half > 0.0) {
        assert!(((pl.face[0].hypot(pl.face[1])) - 1.0).abs() < 1e-3, "{} faces nowhere", pl.name);
        let front = [pl.x + pl.face[0] * pl.half, pl.z + pl.face[1] * pl.half];
        assert!(net.nearest(front[0], front[1], 40.0).is_some(), "{}'s front is on no road ({:?} at {:.1}, {:.1} facing {:?}; nearest {:?})", pl.name, pl.kind, pl.x, pl.z, pl.face, net.nearest(front[0], front[1], 200.0).map(|h| (net.name(h.edge).to_string(), h.d)));
    }
    assert!(net.plots.len() > 1000);
    for p in &net.plots {
        // (a place's site is a plot of no edge)
        assert!((p.edge as usize) < net.edges.len() || (p.kind == PlotKind::Place && p.edge == u32::MAX));
        assert!(p.w > 0.0 && p.d > 0.0 && (p.nx.hypot(p.nz) - 1.0).abs() < 1e-3);
        if p.district != u16::MAX && p.kind != PlotKind::Place {
            assert_eq!(l.land(p.centre()), Land::District(p.district), "a plot at {:?} outside its district", p.centre());
        }
    }
}
