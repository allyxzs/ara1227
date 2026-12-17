use ara1227::grafico::chart_svg;
use ara1227::json::parse_lines;
use ara1227::nucleo::{bottleneck, demo_lines, evaluate, status, summary_json, LineShift};
use ara1227::web::PAGE;

#[test]
fn demo_ranking() {
    let s = evaluate(&demo_lines()).unwrap();
    assert_eq!(s.count, 5);
    assert_eq!(s.best, "Line B · Morning");
    assert_eq!(s.worst, "Line C · Night");
    assert!(s.ranking[0].oee > 0.85);
    assert_eq!(s.ranking[0].status, "world_class");
    assert!(s.ranking[4].oee < 0.55);
    assert_eq!(s.ranking[4].status, "fair");
    assert_eq!(s.total_produced, 25160.0);
    assert_eq!(s.total_target, 29000.0);
    assert_eq!(s.mean_oee, 0.7733);
}

#[test]
fn oee_formula() {
    // A=450/480=.9375, P=5400/(450*12)=1.0 capped from 1.0, Q=5130/5400=.95
    let l = vec![LineShift {
        line: "X".into(), shift: "S".into(), planned_minutes: 480.0,
        downtime_minutes: 30.0, ideal_rate: 12.0, produced: 5400.0,
        good: 5130.0, target: 6000.0,
    }];
    let s = evaluate(&l).unwrap();
    let p = &s.ranking[0];
    assert_eq!(p.availability, 0.9375);
    assert_eq!(p.quality, 0.95);
    assert!((p.oee - 0.8906).abs() < 0.0002);
    assert_eq!(p.attainment, 0.9);
    assert_eq!(p.scrap, 270.0);
}

#[test]
fn performance_capped() {
    let l = vec![LineShift {
        line: "X".into(), shift: "S".into(), planned_minutes: 100.0,
        downtime_minutes: 0.0, ideal_rate: 10.0, produced: 1200.0,
        good: 1200.0, target: 1000.0,
    }];
    let p = &evaluate(&l).unwrap().ranking[0];
    assert_eq!(p.performance_raw, 1.2);
    assert_eq!(p.performance, 1.0);
    assert_eq!(p.oee, 1.0);
}

#[test]
fn status_and_bottleneck() {
    assert_eq!(status(0.9), "world_class");
    assert_eq!(status(0.7), "good");
    assert_eq!(status(0.5), "fair");
    assert_eq!(status(0.2), "critical");
    assert_eq!(bottleneck(0.7, 0.9, 0.95), "availability");
    assert_eq!(bottleneck(0.95, 0.7, 0.9), "performance");
    assert_eq!(bottleneck(0.95, 0.9, 0.7), "quality");
}

#[test]
fn errors() {
    assert!(evaluate(&[]).is_err());
    let mut bad = demo_lines();
    bad[0].good = bad[0].produced + 1.0;
    assert!(evaluate(&bad).is_err());
    let mut bad2 = demo_lines();
    bad2[0].downtime_minutes = 999.0;
    assert!(evaluate(&bad2).is_err());
    assert!(parse_lines("{}").is_err());
}

#[test]
fn parse_example_and_json() {
    let raw = std::fs::read_to_string("exemplo/linhas.json").unwrap();
    let lines = parse_lines(&raw).unwrap();
    assert_eq!(lines.len(), 5);
    let s = evaluate(&lines).unwrap();
    assert!(summary_json(&s).contains("\"best\":\"Line B · Morning\""));
    assert!(summary_json(&s).contains("\"oee\":"));
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(&demo_lines()), chart_svg(&demo_lines()));
    assert!(chart_svg(&demo_lines()).contains("Line B"));
    assert!(chart_svg(&demo_lines()).contains("OEE"));
}

#[test]
fn trilingual_page() {
    for needle in ["en:{", "pt:{", "es:{", "localStorage", "ara1227-lang",
                   "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\""] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    for key in ["title", "subtitle", "hero", "availability", "performance", "quality",
                "oee", "produced", "goodunits", "scrap", "downtime", "target",
                "attainment", "bottleneck", "actions", "ranking", "analyze", "limits",
                "st_world_class", "cut_changeover", "calibrate_sensors"] {
        let n = PAGE.matches(&format!("{{{key}:\"")).count()
            + PAGE.matches(&format!(",{key}:\"")).count();
        assert_eq!(n, 3, "key {key}");
    }
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.pt-BR.md", "README.es.md", "assets/demo.gif",
                     "assets/print.png", "assets/grafico.svg", "127.0.0.1:12270"] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}
