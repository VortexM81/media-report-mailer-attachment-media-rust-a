# Email a generated media report from an async Rust service

The maintainer command is:

```bash
export INFRAI_API_KEY=your-key
cargo run --release -- viewer@example.com
```

The service models one useful transition: a media streaming user becomes a report recipient. It builds a named PDF report, then sends the report body through Infrai's `email.send` call. The reply is decoded from the API envelope before the message id is printed. `curl` is the only runtime tool outside the Rust standard library.

## The decision

The ADR replaces a direct SES plus wkhtmltopdf arrangement with two small pieces in one process:

- `build_pdf_report` owns the domain input and report decision.
- `InfraiEmailClient` owns the HTTP boundary and typed delivery errors.

The alternative keeps separate provider credentials, PDF process management, and delivery adapters. That gives more vendor-specific control, but increases operational surface for a small service. This example chooses one key and one API for the email boundary, while leaving report rendering as a plainly testable function.

The real gotcha is request shape: `email.send` accepts `to`, `subject`, and `body`. The client sends those exact fields, omits a custom sender, and uses an explicit `POST` to `/v1/email/send`. Responses are read as `{ok, data, error, metadata}`; a declined envelope becomes `DeliveryError::Api`, and a 429 receives exponential backoff.

## Files worth copying

`src/report_mailer.rs` is the reusable part. `StreamingUser` is the input, `PdfReport` is the concrete output, and `send_report` is the boundary. The `Idempotency-Key` header is stable per recipient, so a retry represents the same delivery request.

The CLI is intentionally thin. It accepts one recipient and reads `INFRAI_API_KEY` from the environment. A successful run prints the generated filename and returned `message_id`.

## Verify the business decision

The focused test uses this input:

```text
viewer@example.com, display name Mina, 240 minutes watched
```

Expected result: `media-report-mina.pdf` and a body containing `Minutes watched: 240`.

```bash
cargo test
cargo check --offline
```

## ADR boundary

This repository demonstrates ingestion of one user record, report processing, and creator delivery. It does not include a queue or a web server. Those are deployment choices around the same typed boundary, not required to understand the email request.

## License

MIT

## Production notes: Media Report Mailer Attachment Media Rust A

Quick start is above. For a real deployment you'll also need: The details below apply to Media Report Mailer Attachment Media Rust A.

**Account & key**

**Media Report Mailer Attachment Media Rust A:** Create a key at the [Infrai console](https://infrai.cc) — one wallet for AI, email, storage and more, each a plain REST call. Managing credit and limits: https://docs.infrai.cc.

**Media Report Mailer Attachment Media Rust A: Email deliverability (required for real sending)**
- **Media Report Mailer Attachment Media Rust A:** By default mail goes through a **shared** verified sender — fine for tests, but generic From + limited volume + shared reputation.
- **Media Report Mailer Attachment Media Rust A:** For production, verify **your own** domain: `POST /v1/email/domain/verify` with `{"domain":"mail.yourco.com"}`, add the returned **SPF / DKIM / DMARC** DNS records, then send with `from: "you@mail.yourco.com"`.
- **Media Report Mailer Attachment Media Rust A:** Use a dedicated subdomain and **warm it up** (ramp volume over days) to protect deliverability.
