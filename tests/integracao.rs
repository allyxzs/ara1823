use ara1823::grafico::chart_svg;
use ara1823::json::parse_input;
use ara1823::nucleo::{analyze, demo_input, result_json};
use ara1823::web::PAGE;

#[test]
fn demo_verdict_and_numbers() {
    let r = analyze(&demo_input()).unwrap();
    assert_eq!(r.feasible, 2);
    assert_eq!(r.best_arrival_min, 785.0);
    assert_eq!(r.min_fare, 150.0);
    assert_eq!(r.verdict, "caution");
    assert!(r.warnings.iter().any(|w| w == "w_missed_checkin"));
    assert!(r.warnings.iter().any(|w| w == "w_deck_too_small"));
}

#[test]
fn taller_vehicle_fits_nowhere_early() {
    let mut input = demo_input();
    input.vehicle_height_m = 4.4;
    let r = analyze(&input).unwrap();
    assert_eq!(r.feasible, 1);
}

#[test]
fn errors() {
    let mut input = demo_input();
    input.crossings.clear();
    assert!(analyze(&input).is_err());
    let mut input = demo_input();
    input.vehicle_height_m = -1.0;
    assert!(analyze(&input).is_err());
    assert!(parse_input("{}").is_err());
}

#[test]
fn parse_example_and_json() {
    let raw = std::fs::read_to_string("exemplo/travessias.json").unwrap();
    let input = parse_input(&raw).unwrap();
    assert_eq!(input.crossings.len(), 4);
    let json = result_json(&analyze(&input).unwrap());
    assert!(json.contains("\"agent\":\"ara1823\""));
    assert!(json.contains("\"verdict\""));
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(), chart_svg());
    assert!(chart_svg().contains("ARA 1823"));
}

#[test]
fn trilingual_page() {
    for needle in ["\"en\":", "\"pt\":", "\"es\":", "localStorage", "ara1823-lang",
                   "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\""] {
        assert!(PAGE.contains(needle), "missing {}", needle);
    }
    for key in ["title", "subtitle", "analyze", "demo", "results", "limits"] {
        let pat = format!("\"{}\":", key);
        assert_eq!(PAGE.matches(&pat).count(), 3, "key {}", key);
    }
}

#[test]
fn readmes_cross_link() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.pt-BR.md", "README.es.md", "assets/demo.gif", "assets/print.png"] {
            assert!(txt.contains(link), "{} missing {}", f, link);
        }
    }
}
