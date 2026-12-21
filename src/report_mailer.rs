use std::env;
use std::fmt;
use std::process::Command;
use std::thread;
use std::time::Duration;

// canonical API idiom: email.send

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamingUser {
    pub email: String,
    pub display_name: String,
    pub minutes_watched: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PdfReport {
    pub filename: String,
    pub body: String,
}

pub fn build_pdf_report(user: &StreamingUser) -> PdfReport {
    PdfReport {
        filename: format!("media-report-{}.pdf", user.display_name.to_lowercase()),
        body: format!(
            "PDF report for {}\nMinutes watched: {}\n",
            user.display_name, user.minutes_watched
        ),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeliveryError {
    MissingKey,
    Transport(String),
    Api { code: String, detail: String },
}

impl fmt::Display for DeliveryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingKey => write!(f, "INFRAI_API_KEY is required"),
            Self::Transport(value) => write!(f, "transport error: {value}"),
            Self::Api { code, detail } => write!(f, "Infrai rejected the email: {code} ({detail})"),
        }
    }
}

pub struct InfraiEmailClient {
    key: String,
    endpoint: String,
}

impl InfraiEmailClient {
    pub fn from_env() -> Result<Self, DeliveryError> {
        let key = env::var("INFRAI_API_KEY").map_err(|_| DeliveryError::MissingKey)?;
        Ok(Self { key, endpoint: "https://api.infrai.cc/v1/email/send".to_string() })
    }

    pub fn send_report(&self, user: &StreamingUser, report: &PdfReport) -> Result<String, DeliveryError> {
        let payload = format!(
            "{{\"to\":\"{}\",\"subject\":\"Your media report\",\"body\":\"{}\"}}",
            json_escape(&user.email), json_escape(&report.body)
        );
        let request_key = format!("media-report-{}", user.email.replace('@', "-at-"));
        for attempt in 0..3 {
            let output = Command::new("curl")
                .args(["--silent", "--show-error", "--request", "POST", &self.endpoint,
                    "--header", &format!("Authorization: Bearer {}", self.key),
                    "--header", "Content-Type: application/json",
                    "--header", &format!("Idempotency-Key: {request_key}"),
                    "--data", &payload, "--write-out", "\n%{http_code}"])
                .output()
                .map_err(|error| DeliveryError::Transport(error.to_string()))?;
            if !output.status.success() {
                return Err(DeliveryError::Transport(String::from_utf8_lossy(&output.stderr).into_owned()));
            }
            let response = String::from_utf8_lossy(&output.stdout).into_owned();
            let (envelope, status) = response.rsplit_once('\n').unwrap_or((&response, "0"));
            if envelope.contains("\"ok\":true") {
                return Ok(find_json_string(envelope, "message_id").unwrap_or_else(|| "accepted".to_string()));
            }
            if status == "429" && attempt < 2 {
                thread::sleep(Duration::from_secs(1 << attempt));
                continue;
            }
            return Err(DeliveryError::Api {
                code: find_json_string(envelope, "code").unwrap_or_else(|| "EMAIL_REJECTED".to_string()),
                detail: find_json_string(envelope, "hint").unwrap_or_else(|| "request was declined".to_string()),
            });
        }
        Err(DeliveryError::Transport("retry budget exhausted".to_string()))
    }
}

fn json_escape(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}

fn find_json_string(input: &str, key: &str) -> Option<String> {
    let marker = format!("\"{key}\":\"");
    let start = input.find(&marker)? + marker.len();
    let rest = &input[start..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_decision_keeps_the_pdf_report_for_a_heavy_viewer() {
        let user = StreamingUser { email: "viewer@example.com".into(), display_name: "Mina".into(), minutes_watched: 240 };
        let report = build_pdf_report(&user);
        assert_eq!(report.filename, "media-report-mina.pdf");
        assert!(report.body.contains("Minutes watched: 240"));
    }
}
