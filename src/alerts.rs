use std::collections::HashMap;
use std::time::Instant;

use serde::Deserialize;

#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Alert {
    metric: String,
    above: Option<f64>,
    below: Option<f64>,
    cooldown_secs: u64,
    // runtime state, not read from the config file
    #[serde(skip)]
    firing: bool,
    #[serde(skip)]
    last_report_time: Option<Instant>,
}

// checks alerts against config, and mutates alert state:
// time since, firing
pub fn check_alerts(alerts: &mut [Alert], metrics: &HashMap<String, f64>) -> (Vec<String>, Vec<String>) {
    let mut to_report = Vec::new();
    let mut resolved = Vec::new();

    for alert in alerts {
        let Some(&value) = metrics.get(&alert.metric) else { continue };

        let mut breach = None;
        if let Some(limit) = alert.above
            && value > limit
        {
            breach = Some(format!("above {limit}"));
        }
        if let Some(limit) = alert.below
            && value < limit
        {
            breach = Some(format!("below {limit}"));
        }

        let Some(reason) = breach else {
            if alert.firing {
                alert.firing = false;
                resolved.push(format!("{}: {value:.1} (resolved)", alert.metric));
            }
            continue;
        };
        if alert.firing {
            continue;
        }

        // breach gets blocked by cooldown; retry next tick
        let cooled = match alert.last_report_time {
            Some(t) => t.elapsed().as_secs() >= alert.cooldown_secs,
            None => true,
        };
        if cooled {
            to_report.push(format!("{}: {value:.1} ({reason})", alert.metric));
            alert.firing = true;
            alert.last_report_time = Some(Instant::now());
        }
    }

    (to_report, resolved)
}
