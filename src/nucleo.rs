//! ARA 1823 Boat and Ferry Planner — pure domain core, no external crates.

#[derive(Debug, Clone)]
pub struct Crossing {
    pub name: String,
    pub depart_min: f64,
    pub duration_min: f64,
    pub checkin_lead_min: f64,
    pub deck_height_m: f64,
    pub deck_length_m: f64,
    pub fare: f64,
}

#[derive(Debug, Clone)]
pub struct Input {
    pub vehicle_height_m: f64,
    pub vehicle_length_m: f64,
    pub arrive_port_min: f64,
    pub crossings: Vec<Crossing>,
}

#[derive(Debug, Clone)]
pub struct Row {
    pub name: String,
    pub depart_min: f64,
    pub deadline_min: f64,
    pub slack_min: f64,
    pub arrival_min: f64,
    pub fare: f64,
    pub status: String,
}

#[derive(Debug, Clone)]
pub struct Result_ {
    pub verdict: String,
    pub feasible: usize,
    pub best_arrival_min: f64,
    pub min_fare: f64,
    pub max_slack_min: f64,
    pub warnings: Vec<String>,
    pub rows: Vec<Row>,
}

pub fn demo_input() -> Input {
    Input {
        vehicle_height_m: 2.6,
        vehicle_length_m: 5.2,
        arrive_port_min: 420.0,
        crossings: vec![
            Crossing { name: "Aurora 07:30".into(), depart_min: 450.0, duration_min: 95.0, checkin_lead_min: 45.0, deck_height_m: 3.0, deck_length_m: 6.0, fare: 120.0 },
            Crossing { name: "Brisa 09:00".into(), depart_min: 540.0, duration_min: 80.0, checkin_lead_min: 40.0, deck_height_m: 2.4, deck_length_m: 5.5, fare: 95.0 },
            Crossing { name: "Maré 11:15".into(), depart_min: 675.0, duration_min: 110.0, checkin_lead_min: 60.0, deck_height_m: 4.2, deck_length_m: 9.0, fare: 150.0 },
            Crossing { name: "Noturna 22:00".into(), depart_min: 1320.0, duration_min: 420.0, checkin_lead_min: 90.0, deck_height_m: 4.5, deck_length_m: 10.0, fare: 260.0 },
        ],
    }
}

fn warn(warnings: &mut Vec<String>, code: &str) {
    if !warnings.iter().any(|w| w == code) {
        warnings.push(code.to_string());
    }
}

pub fn analyze(input: &Input) -> Result<Result_, String> {
    if input.vehicle_height_m <= 0.0 || input.vehicle_length_m <= 0.0 {
        return Err("vehicle dimensions must be positive".into());
    }
    if !(0.0..1440.0).contains(&input.arrive_port_min) {
        return Err("arrive_port_min must be 0..1440".into());
    }
    if input.crossings.is_empty() {
        return Err("crossings must be a non-empty list".into());
    }
    let mut warnings = Vec::new();
    let mut rows = Vec::new();
    for c in &input.crossings {
        if c.duration_min <= 0.0 || c.checkin_lead_min < 0.0 || c.fare < 0.0
            || c.deck_height_m <= 0.0 || c.deck_length_m <= 0.0
            || !(0.0..1440.0).contains(&c.depart_min)
        {
            return Err(format!("crossing values out of range: {}", c.name));
        }
        let deadline = c.depart_min - c.checkin_lead_min;
        let slack = deadline - input.arrive_port_min;
        let fits = input.vehicle_height_m <= c.deck_height_m
            && input.vehicle_length_m <= c.deck_length_m;
        let status = if !fits {
            warn(&mut warnings, "w_deck_too_small");
            "too_small"
        } else if slack < 0.0 {
            warn(&mut warnings, "w_missed_checkin");
            "missed"
        } else {
            "feasible"
        };
        if fits && slack < 0.0 {
            warn(&mut warnings, "w_missed_checkin");
        }
        rows.push(Row {
            name: c.name.clone(),
            depart_min: c.depart_min,
            deadline_min: deadline,
            slack_min: slack,
            arrival_min: c.depart_min + c.duration_min,
            fare: c.fare,
            status: status.to_string(),
        });
    }
    let feas: Vec<&Row> = rows.iter().filter(|r| r.status == "feasible").collect();
    let feasible = feas.len();
    let (best_arrival, min_fare, max_slack) = if feas.is_empty() {
        warn(&mut warnings, "w_no_feasible");
        (0.0, 0.0, 0.0)
    } else {
        (
            feas.iter().map(|r| r.arrival_min).fold(f64::INFINITY, f64::min),
            feas.iter().map(|r| r.fare).fold(f64::INFINITY, f64::min),
            feas.iter().map(|r| r.slack_min).fold(f64::NEG_INFINITY, f64::max),
        )
    };
    let verdict = if feasible == 0 {
        "none_feasible"
    } else if warnings.is_empty() {
        "feasible"
    } else {
        "caution"
    };
    Ok(Result_ {
        verdict: verdict.to_string(),
        feasible,
        best_arrival_min: best_arrival,
        min_fare,
        max_slack_min: max_slack,
        warnings,
        rows,
    })
}

fn num(v: f64) -> String {
    if v == v.trunc() {
        format!("{}", v as i64)
    } else {
        format!("{:.2}", v)
    }
}

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

pub fn result_json(r: &Result_) -> String {
    let warnings: Vec<String> = r.warnings.iter().map(|w| format!("\"{}\"", w)).collect();
    let rows: Vec<String> = r.rows.iter().map(|row| format!(
        "{{\"name\":\"{}\",\"depart_min\":{},\"deadline_min\":{},\"slack_min\":{},\"arrival_min\":{},\"fare\":{},\"status\":\"{}\"}}",
        escape(&row.name), num(row.depart_min), num(row.deadline_min), num(row.slack_min),
        num(row.arrival_min), num(row.fare), row.status)).collect();
    format!(
        "{{\"agent\":\"ara1823\",\"verdict\":\"{}\",\"metrics\":[         {{\"key\":\"feasible\",\"value\":{},\"unit\":\"\"}},         {{\"key\":\"best_arrival_min\",\"value\":{},\"unit\":\"min\"}},         {{\"key\":\"min_fare\",\"value\":{},\"unit\":\"\"}},         {{\"key\":\"max_slack_min\",\"value\":{},\"unit\":\"min\"}}],         \"warnings\":[{}],\"rows\":[{}]}}",
        r.verdict, r.feasible, num(r.best_arrival_min), num(r.min_fare),
        num(r.max_slack_min), warnings.join(","), rows.join(","))
}
