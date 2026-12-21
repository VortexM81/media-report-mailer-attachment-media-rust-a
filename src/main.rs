mod report_mailer;

use report_mailer::{build_pdf_report, InfraiEmailClient, StreamingUser};

fn main() {
    let mut args = std::env::args().skip(1);
    let email = args.next().unwrap_or_else(|| {
        eprintln!("usage: media-report-mailer recipient@example.com");
        std::process::exit(2);
    });
    let user = StreamingUser { email, display_name: "Media user".to_string(), minutes_watched: 180 };
    let report = build_pdf_report(&user);
    let client = InfraiEmailClient::from_env().unwrap_or_else(|error| {
        eprintln!("{error}");
        std::process::exit(1);
    });
    match client.send_report(&user, &report) {
        Ok(message_id) => println!("sent {} as {message_id}", report.filename),
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    }
}
