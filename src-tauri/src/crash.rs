use crate::adb;
use crate::models::CrashReport;

fn content_of(line: &str) -> Option<&str> {
    line.find("AndroidRuntime: ")
        .map(|idx| &line[idx + "AndroidRuntime: ".len()..])
}

/// Analisa buffer crash logcat.
pub fn analyze(serial: &str) -> Result<Vec<CrashReport>, String> {
    let mut raw = adb::shell(serial, "logcat -d -b crash").unwrap_or_default();
    if raw.trim().is_empty() {
        raw = adb::shell(serial, "logcat -d -t 5000").unwrap_or_default();
    }
    Ok(parse(&raw))
}

pub fn parse(raw: &str) -> Vec<CrashReport> {
    let mut reports: Vec<CrashReport> = Vec::new();
    let mut cur: Option<CrashReport> = None;

    for line in raw.lines() {
        if line.contains("FATAL EXCEPTION") {
            if let Some(c) = cur.take() {
                reports.push(c);
            }
            let time = line.split_whitespace().take(2).collect::<Vec<_>>().join(" ");
            let thread = content_of(line)
                .map(|c| c.replace("FATAL EXCEPTION:", "").trim().to_string())
                .unwrap_or_default();
            cur = Some(CrashReport {
                time,
                process: String::new(),
                exception: String::new(),
                cause: None,
                stack: Vec::new(),
            });
            // simpan thread di cause? tidak; biarkan exception diisi nanti
            let _ = thread;
            continue;
        }
        if let Some(c) = cur.as_mut() {
            if let Some(content) = content_of(line) {
                let c2 = content.trim();
                if let Some(rest) = c2.strip_prefix("Process:") {
                    c.process = rest.split(',').next().unwrap_or("").trim().to_string();
                } else if let Some(rest) = c2.strip_prefix("Caused by:") {
                    c.cause = Some(rest.trim().to_string());
                } else if c2.starts_with("at ") || c2.starts_with("...") {
                    if c.stack.len() < 40 {
                        c.stack.push(c2.to_string());
                    }
                } else if c.exception.is_empty()
                    && (c2.contains("Exception") || c2.contains("Error") || c2.contains("Throwable"))
                {
                    c.exception = c2.to_string();
                }
            }
        }
    }
    if let Some(c) = cur.take() {
        reports.push(c);
    }

    reports
        .into_iter()
        .filter(|r| !r.exception.is_empty() || !r.stack.is_empty())
        .rev()
        .take(20)
        .collect()
}