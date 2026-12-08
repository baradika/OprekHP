use crate::adb;
use crate::models::CrashReport;

/// Return the payload of an `AndroidRuntime` logcat line.
fn runtime_payload(line: &str) -> Option<&str> {
    const TAG: &str = "AndroidRuntime: ";
    line.find(TAG).map(|idx| &line[idx + TAG.len()..])
}

/// Analyze the logcat crash buffer, falling back to the main buffer when empty.
pub fn analyze(serial: &str) -> Result<Vec<CrashReport>, String> {
    let mut raw = adb::shell(serial, "logcat -d -b crash").unwrap_or_default();
    if raw.trim().is_empty() {
        raw = adb::shell(serial, "logcat -d -t 5000").unwrap_or_default();
    }
    Ok(parse(&raw))
}

/// Parse crash blocks from raw logcat text.
pub fn parse(raw: &str) -> Vec<CrashReport> {
    let mut reports: Vec<CrashReport> = Vec::new();
    let mut current: Option<CrashReport> = None;

    for line in raw.lines() {
        if line.contains("FATAL EXCEPTION") {
            if let Some(report) = current.take() {
                reports.push(report);
            }
            let time = line
                .split_whitespace()
                .take(2)
                .collect::<Vec<_>>()
                .join(" ");
            current = Some(CrashReport {
                time,
                process: String::new(),
                exception: String::new(),
                cause: None,
                stack: Vec::new(),
            });
            continue;
        }

        let Some(report) = current.as_mut() else {
            continue;
        };
        let Some(payload) = runtime_payload(line) else {
            continue;
        };
        let payload = payload.trim();

        if let Some(rest) = payload.strip_prefix("Process:") {
            report.process = rest.split(',').next().unwrap_or("").trim().to_string();
        } else if let Some(rest) = payload.strip_prefix("Caused by:") {
            report.cause = Some(rest.trim().to_string());
        } else if payload.starts_with("at ") || payload.starts_with("...") {
            if report.stack.len() < 40 {
                report.stack.push(payload.to_string());
            }
        } else if report.exception.is_empty()
            && (payload.contains("Exception")
                || payload.contains("Error")
                || payload.contains("Throwable"))
        {
            report.exception = payload.to_string();
        }
    }

    if let Some(report) = current.take() {
        reports.push(report);
    }

    let mut parsed: Vec<CrashReport> = reports
        .into_iter()
        .filter(|report| !report.exception.is_empty() || !report.stack.is_empty())
        .collect();

    // Most recent first.
    parsed.reverse();
    parsed.truncate(20);
    parsed
}

#[cfg(test)]
mod tests {
    use super::parse;

    const SAMPLE: &str = "\
12-08 23:53:33.011 22136 22136 E AndroidRuntime: FATAL EXCEPTION: main
12-08 23:53:33.011 22136 22136 E AndroidRuntime: Process: com.example.app, PID: 22136
12-08 23:53:33.011 22136 22136 E AndroidRuntime: java.lang.NoClassDefFoundError: x
12-08 23:53:33.011 22136 22136 E AndroidRuntime: \tat com.example.A.run(A.java:1)
12-08 23:53:33.011 22136 22136 E AndroidRuntime: Caused by: java.lang.ClassNotFoundException: y
";

    #[test]
    fn parses_process_exception_and_cause() {
        let reports = parse(SAMPLE);
        assert_eq!(reports.len(), 1);
        let report = &reports[0];
        assert_eq!(report.process, "com.example.app");
        assert_eq!(report.exception, "java.lang.NoClassDefFoundError: x");
        assert_eq!(
            report.cause.as_deref(),
            Some("java.lang.ClassNotFoundException: y")
        );
        assert_eq!(report.stack.len(), 1);
    }
}
