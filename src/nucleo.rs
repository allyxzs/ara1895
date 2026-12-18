//! Coffee origin trip core: harvest windows, altitude bands, ranking.
use crate::json::escape;

#[derive(Clone, Debug)]
pub struct Farm {
    pub name: String, pub region: String, pub country: String,
    pub altitude_m: f64, pub harvest_start: u32, pub harvest_end: u32,
    pub process: String, pub visit_days: f64, pub cup_score: f64,
}
#[derive(Clone, Debug)]
pub struct Report { pub farm: Farm, pub in_season: bool, pub band: &'static str }
#[derive(Clone, Debug)]
pub struct Summary {
    pub month: u32, pub reports: Vec<Report>, pub count: usize,
    pub in_season: usize, pub visit_days_in_season: f64,
    pub mean_altitude_m: f64, pub best_month: u32, pub best_month_count: usize,
}
pub fn demo_farms() -> Vec<Farm> {
    let f = |name: &str, region: &str, country: &str, alt: f64, hs: u32, he: u32, proc: &str, days: f64, cup: f64| Farm {
        name: name.into(), region: region.into(), country: country.into(), altitude_m: alt,
        harvest_start: hs, harvest_end: he, process: proc.into(), visit_days: days, cup_score: cup };
    vec![
        f("Fazenda Cerrado Alto", "Cerrado Mineiro", "Brazil", 1100.0, 5, 9, "natural", 2.0, 86.0),
        f("Sítio Sul de Minas", "Sul de Minas", "Brazil", 1000.0, 5, 9, "honey", 2.0, 85.0),
        f("Finca Huila Alta", "Huila", "Colombia", 1600.0, 4, 7, "washed", 3.0, 88.0),
        f("Yirgacheffe Garden", "Yirgacheffe", "Ethiopia", 2000.0, 10, 1, "washed", 3.0, 90.0),
        f("Antigua Volcán", "Antigua", "Guatemala", 1550.0, 11, 3, "washed", 2.0, 87.0),
        f("Tarrazú Loma", "Tarrazú", "Costa Rica", 1900.0, 11, 2, "honey", 2.0, 89.0),
    ]
}
pub fn in_harvest(f: &Farm, month: u32) -> bool {
    if f.harvest_start <= f.harvest_end {
        month >= f.harvest_start && month <= f.harvest_end
    } else {
        month >= f.harvest_start || month <= f.harvest_end
    }
}
pub fn altitude_band(alt: f64) -> &'static str {
    if alt >= 1600.0 { "high" } else if alt >= 1000.0 { "mid" } else { "low" }
}
pub fn plan(farms: &[Farm], month: u32) -> Result<Summary, String> {
    if farms.is_empty() { return Err("no farms".into()); }
    if !(1..=12).contains(&month) { return Err("month must be 1..12".into()); }
    for f in farms {
        if !(1..=12).contains(&f.harvest_start) || !(1..=12).contains(&f.harvest_end) {
            return Err(format!("harvest months out of range for {}", f.name));
        }
        if f.altitude_m < 0.0 || f.visit_days <= 0.0 || !(0.0..=100.0).contains(&f.cup_score) {
            return Err(format!("invalid numbers for {}", f.name));
        }
    }
    let mut reports: Vec<Report> = farms.iter().map(|f| Report {
        in_season: in_harvest(f, month), band: altitude_band(f.altitude_m), farm: f.clone(),
    }).collect();
    reports.sort_by(|a, b| b.in_season.cmp(&a.in_season)
        .then(b.farm.cup_score.partial_cmp(&a.farm.cup_score).unwrap()));
    let in_season = reports.iter().filter(|r| r.in_season).count();
    let visit_days_in_season: f64 = reports.iter().filter(|r| r.in_season).map(|r| r.farm.visit_days).sum();
    let mean_altitude_m = farms.iter().map(|f| f.altitude_m).sum::<f64>() / farms.len() as f64;
    let (mut best_month, mut best_month_count) = (1u32, 0usize);
    for m in 1..=12u32 {
        let c = farms.iter().filter(|f| in_harvest(f, m)).count();
        if c > best_month_count { best_month = m; best_month_count = c; }
    }
    Ok(Summary { month, count: farms.len(), reports, in_season, visit_days_in_season,
                 mean_altitude_m, best_month, best_month_count })
}
pub fn demo_summary() -> Summary { plan(&demo_farms(), 6).unwrap() }
pub fn summary_json(s: &Summary) -> String {
    let cards: Vec<String> = s.reports.iter().map(|r| format!(
        "{{\"title\":\"{}\",\"sub\":\"{} · {}\",\"badge\":\"{}\",\"value\":\"{:.0} m\",\"detail\":\"harvest {}-{} · {} · cup {:.0} · visit {:.0} d · {} altitude\"}}",
        escape(&r.farm.name), escape(&r.farm.region), escape(&r.farm.country),
        if r.in_season { "in_season" } else { "off_season" }, r.farm.altitude_m,
        r.farm.harvest_start, r.farm.harvest_end, escape(&r.farm.process), r.farm.cup_score,
        r.farm.visit_days, r.band)).collect();
    format!("{{\"month\":{},\"count\":{},\"in_season\":{},\"visit_days_in_season\":{},\"mean_altitude_m\":{:.1},\"best_month\":{},\"best_month_count\":{},\"stats\":[{{\"k\":\"stat_farms\",\"v\":\"{}\"}},{{\"k\":\"stat_inseason\",\"v\":\"{}\"}},{{\"k\":\"stat_days\",\"v\":\"{:.0}\"}},{{\"k\":\"stat_bestmonth\",\"v\":\"{}\"}}],\"cards\":[{}]}}",
        s.month, s.count, s.in_season, s.visit_days_in_season, s.mean_altitude_m,
        s.best_month, s.best_month_count, s.count, s.in_season, s.visit_days_in_season,
        s.best_month, cards.join(","))
}
