//! Core of ARA 1227 Industrial Production Panel.
//! OEE = Availability x Performance x Quality, per line/shift, vs target.

#[derive(Debug, Clone, PartialEq)]
pub struct LineShift {
    pub line: String,
    pub shift: String,
    pub planned_minutes: f64,
    pub downtime_minutes: f64,
    pub ideal_rate: f64, // units per minute at ideal speed
    pub produced: f64,
    pub good: f64,
    pub target: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Panel {
    pub line: String,
    pub shift: String,
    pub planned_minutes: f64,
    pub downtime_minutes: f64,
    pub operating_minutes: f64,
    pub produced: f64,
    pub good: f64,
    pub scrap: f64,
    pub target: f64,
    pub availability: f64, // 0..1
    pub performance: f64,  // 0..1 (capped; raw kept in performance_raw)
    pub performance_raw: f64,
    pub quality: f64, // 0..1
    pub oee: f64,     // 0..1
    pub attainment: f64, // produced / target
    pub status: &'static str, // world_class|good|fair|critical
    pub bottleneck: &'static str, // availability|performance|quality
    pub actions: Vec<&'static str>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub count: usize,
    pub mean_oee: f64,
    pub total_produced: f64,
    pub total_good: f64,
    pub total_target: f64,
    pub total_scrap: f64,
    pub total_downtime: f64,
    pub attainment: f64,
    pub best: String,
    pub worst: String,
    pub ranking: Vec<Panel>, // best OEE first
}

fn round4(v: f64) -> f64 {
    (v * 10000.0).round() / 10000.0
}

pub fn status(oee: f64) -> &'static str {
    if oee >= 0.85 {
        "world_class"
    } else if oee >= 0.65 {
        "good"
    } else if oee >= 0.45 {
        "fair"
    } else {
        "critical"
    }
}

pub fn bottleneck(a: f64, p: f64, q: f64) -> &'static str {
    if a <= p && a <= q {
        "availability"
    } else if p <= q {
        "performance"
    } else {
        "quality"
    }
}

pub fn actions_for(bottleneck: &str) -> Vec<&'static str> {
    match bottleneck {
        "availability" => vec!["cut_changeover", "plan_maintenance", "log_stops"],
        "performance" => vec!["check_speed_losses", "feed_material", "train_operators"],
        _ => vec!["inspect_first_piece", "root_cause_scrap", "calibrate_sensors"],
    }
}

pub fn evaluate(lines: &[LineShift]) -> Result<Summary, String> {
    if lines.is_empty() {
        return Err("no lines".into());
    }
    let mut ranking = Vec::new();
    for l in lines {
        if l.line.is_empty() || l.shift.is_empty() {
            return Err("line/shift without name".into());
        }
        if l.planned_minutes <= 0.0 {
            return Err(format!("planned_minutes must be > 0 in {}", l.line));
        }
        if l.downtime_minutes < 0.0 || l.downtime_minutes > l.planned_minutes {
            return Err(format!("downtime out of range in {}", l.line));
        }
        if l.ideal_rate <= 0.0 {
            return Err(format!("ideal_rate must be > 0 in {}", l.line));
        }
        if l.produced < 0.0 || l.good < 0.0 || l.good > l.produced {
            return Err(format!("produced/good out of range in {}", l.line));
        }
        if l.target <= 0.0 {
            return Err(format!("target must be > 0 in {}", l.line));
        }
        let operating = l.planned_minutes - l.downtime_minutes;
        let availability = operating / l.planned_minutes;
        let theoretical = operating * l.ideal_rate;
        let performance_raw = if theoretical > 0.0 { l.produced / theoretical } else { 0.0 };
        let performance = performance_raw.min(1.0);
        let quality = if l.produced > 0.0 { l.good / l.produced } else { 0.0 };
        let oee = availability * performance * quality;
        let bn = bottleneck(availability, performance, quality);
        ranking.push(Panel {
            line: l.line.clone(),
            shift: l.shift.clone(),
            planned_minutes: l.planned_minutes,
            downtime_minutes: l.downtime_minutes,
            operating_minutes: operating,
            produced: l.produced,
            good: l.good,
            scrap: l.produced - l.good,
            target: l.target,
            availability: round4(availability),
            performance: round4(performance),
            performance_raw: round4(performance_raw),
            quality: round4(quality),
            oee: round4(oee),
            attainment: round4(l.produced / l.target),
            status: status(oee),
            bottleneck: bn,
            actions: actions_for(bn),
        });
    }
    ranking.sort_by(|a, b| b.oee.partial_cmp(&a.oee).unwrap());
    let total_produced: f64 = ranking.iter().map(|p| p.produced).sum();
    let total_target: f64 = ranking.iter().map(|p| p.target).sum();
    Ok(Summary {
        count: ranking.len(),
        mean_oee: round4(ranking.iter().map(|p| p.oee).sum::<f64>() / ranking.len() as f64),
        total_produced,
        total_good: ranking.iter().map(|p| p.good).sum(),
        total_target,
        total_scrap: ranking.iter().map(|p| p.scrap).sum(),
        total_downtime: ranking.iter().map(|p| p.downtime_minutes).sum(),
        attainment: round4(total_produced / total_target),
        best: format!("{} · {}", ranking[0].line, ranking[0].shift),
        worst: format!(
            "{} · {}",
            ranking[ranking.len() - 1].line,
            ranking[ranking.len() - 1].shift
        ),
        ranking,
    })
}

pub fn demo_lines() -> Vec<LineShift> {
    vec![
        LineShift { line: "Line A".into(), shift: "Morning".into(), planned_minutes: 480.0, downtime_minutes: 28.0, ideal_rate: 12.0, produced: 5250.0, good: 5145.0, target: 5400.0 },
        LineShift { line: "Line A".into(), shift: "Afternoon".into(), planned_minutes: 480.0, downtime_minutes: 64.0, ideal_rate: 12.0, produced: 4480.0, good: 4301.0, target: 5400.0 },
        LineShift { line: "Line B".into(), shift: "Morning".into(), planned_minutes: 480.0, downtime_minutes: 18.0, ideal_rate: 9.0, produced: 4020.0, good: 3980.0, target: 4100.0 },
        LineShift { line: "Line C".into(), shift: "Night".into(), planned_minutes: 420.0, downtime_minutes: 95.0, ideal_rate: 15.0, produced: 3510.0, good: 3194.0, target: 5600.0 },
        LineShift { line: "Packing".into(), shift: "Morning".into(), planned_minutes: 480.0, downtime_minutes: 42.0, ideal_rate: 20.0, produced: 7900.0, good: 7663.0, target: 8500.0 },
    ]
}

pub fn summary_json(s: &Summary) -> String {
    let items: Vec<String> = s
        .ranking
        .iter()
        .map(|p| {
            let acts: Vec<String> = p.actions.iter().map(|x| format!("\"{}\"", x)).collect();
            format!(
                "{{\"line\":\"{}\",\"shift\":\"{}\",\"planned_minutes\":{},\"downtime_minutes\":{},\"operating_minutes\":{},\"produced\":{},\"good\":{},\"scrap\":{},\"target\":{},\"availability\":{},\"performance\":{},\"performance_raw\":{},\"quality\":{},\"oee\":{},\"attainment\":{},\"status\":\"{}\",\"bottleneck\":\"{}\",\"actions\":[{}]}}",
                crate::json::escape(&p.line), crate::json::escape(&p.shift),
                p.planned_minutes, p.downtime_minutes, p.operating_minutes,
                p.produced, p.good, p.scrap, p.target,
                p.availability, p.performance, p.performance_raw, p.quality,
                p.oee, p.attainment, p.status, p.bottleneck, acts.join(",")
            )
        })
        .collect();
    format!(
        "{{\"agent\":\"ara1227\",\"date\":\"2026-12-17\",\"count\":{},\"mean_oee\":{},\"total_produced\":{},\"total_good\":{},\"total_target\":{},\"total_scrap\":{},\"total_downtime\":{},\"attainment\":{},\"best\":\"{}\",\"worst\":\"{}\",\"ranking\":[{}]}}",
        s.count, s.mean_oee, s.total_produced, s.total_good, s.total_target,
        s.total_scrap, s.total_downtime, s.attainment,
        crate::json::escape(&s.best), crate::json::escape(&s.worst), items.join(",")
    )
}
