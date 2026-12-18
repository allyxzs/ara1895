use ara1895::grafico::chart_svg;
use ara1895::json::parse_input;
use ara1895::nucleo::{demo_summary, summary_json, Summary};
use ara1895::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(s: &Summary, lang: &str) {
    let title = match lang {
        "pt" => "ARA 1895 — Planejador de Viagem à Origem do Café (demo, 2026-12-18)",
        "es" => "ARA 1895 — Planificador de Viaje al Origen del Café (demo, 2026-12-18)",
        _ => "ARA 1895 — Coffee Origin Trip Planner (demo, 2026-12-18)",
    };
    println!("{}", title);
    for r in &s.reports {
        println!("- {:<22} {:<16} {:>5.0} m  harvest {}-{}  {:<11} cup {:.0}  visit {:.0} d",
            r.farm.name, r.farm.region, r.farm.altitude_m, r.farm.harvest_start, r.farm.harvest_end,
            if r.in_season { "in_season" } else { "off_season" }, r.farm.cup_score, r.farm.visit_days);
    }
    println!("month {} · {}/{} farms in harvest · {:.0} visit days in season · mean altitude {:.0} m · best month {} ({} farms)",
        s.month, s.in_season, s.count, s.visit_days_in_season, s.mean_altitude_m, s.best_month, s.best_month_count);
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:18950").expect("bind 127.0.0.1:18950");
    println!("ARA 1895 Coffee Origin Trip Planner at http://127.0.0.1:18950");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let m = stream.read(&mut buf).unwrap_or(0);
            if m == 0 { break; }
            raw.extend_from_slice(&buf[..m]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                        .and_then(|v| v.trim().parse().ok()))
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
            if raw.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                "{\"ok\":true,\"agente\":\"ara1895\",\"porta\":18950}");
        } else if first.starts_with("GET /api/demo") {
            respond(&mut stream, "200 OK", "application/json", &summary_json(&demo_summary()));
        } else if first.starts_with("POST /api/plan") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_input(body) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"error\":\"{}\"}}", e)),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str()).unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1895 1.0.0"),
        "demo" => show(&demo_summary(), lang),
        "plan" => {
            let path = args.get(1).expect("usage: ara1895 plan exemplo/");
            let raw = std::fs::read_to_string(path).unwrap_or_else(|_| format!("{{\"query\":\"{}\"}}", path));
            match parse_input(&raw) {
                Ok(s) => show(&s, lang),
                Err(e) => { eprintln!("error: {}", e); std::process::exit(1); }
            }
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg()).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | plan <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
