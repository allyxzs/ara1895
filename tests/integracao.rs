use ara1895::json::parse_input;
use ara1895::nucleo::{altitude_band, demo_farms, demo_summary, in_harvest, plan};
use ara1895::web::PAGE;

#[test]
fn demo_june_has_three_in_harvest() {
    let s = demo_summary();
    assert_eq!(s.count, 6);
    assert_eq!(s.in_season, 3);
    assert_eq!(s.visit_days_in_season, 7.0);
    assert!(s.reports[0].in_season);
}
#[test]
fn harvest_window_wraps_year() {
    let farms = demo_farms();
    let yirg = &farms[3];
    assert!(in_harvest(yirg, 12) && in_harvest(yirg, 1) && !in_harvest(yirg, 6));
}
#[test]
fn altitude_bands() {
    assert_eq!(altitude_band(2000.0), "high");
    assert_eq!(altitude_band(1100.0), "mid");
    assert_eq!(altitude_band(600.0), "low");
}
#[test]
fn best_month_and_validation() {
    let s = plan(&demo_farms(), 11).unwrap();
    assert_eq!(s.best_month_count, 3);
    assert!(plan(&demo_farms(), 13).is_err());
    assert!(plan(&[], 6).is_err());
}
#[test]
fn parse_example_json() {
    let s = parse_input("{\"month\":11,\"farms\":[{\"name\":\"X\",\"region\":\"R\",\"country\":\"C\",\"altitude_m\":1500,\"harvest_start\":11,\"harvest_end\":2,\"process\":\"washed\",\"visit_days\":2,\"cup_score\":88}]}").unwrap();
    assert_eq!(s.in_season, 1);
}
#[test]
fn page_is_trilingual() {
    for needle in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                   "ara1895-lang", "Coffee Origin Trip Planner",
                   "Planejador de Viagem", "Planificador de Viaje"] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
}
#[test]
fn readmes_exist_and_link() {
    let root = env!("CARGO_MANIFEST_DIR");
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(format!("{root}/{f}")).unwrap();
        assert!(text.contains("README.pt-BR.md") && text.contains("README.es.md"), "{f}");
    }
}
