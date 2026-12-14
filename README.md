# `kerberos-gss`

> [!WARNING]
> **NB: Beta software — use with caution.** This crate is in beta and under active development; public APIs and interfaces may change without further notice prior to `1.0`.

Pure-Rust, runtime-agnostic **Kerberos 5 (RFC 4120)**, **GSS-API v2 Kerberos mechanism (RFC 4121)**, and **SASL/GSSAPI (RFC 4752)** client — `#![forbid(unsafe_code)]`, zero C `libkrb5`/`libgssapi` FFI, and zero async runtime lock-in.

Works identically on **Glommio `io_uring` (`!Send`)**, **Tokio (`Send`)**, `smol`, `compio`, or deterministic sans-IO simulators via a 2-method [`KdcTransport`] trait.

---

## Features

- **MIT Kerberos keytab (`0x0502`)** — file path or zeroized in-memory bytes, deleted-hole skipping, automatic highest-`kvno` & strongest-enctype selection (`AES256-CTS-HMAC-SHA1-96`, `AES256-CTS-HMAC-SHA384-192`, `AES128-CTS-HMAC-SHA1-96`, `AES128-CTS-HMAC-SHA256-128`, `RC4-HMAC`).
- **MIT Kerberos `FILE:` credential cache (`0x0503` / `0x0504`)** — explicit path, `KRB5CCNAME`, or zeroized in-memory bytes; skips `X-CACHECONF:` pseudo-entries and reuses cached service tickets or TGTs.
- **Password `AS-REQ` / `AS-REP`** — full `KDC_ERR_PREAUTH_REQUIRED` + `PA-ETYPE-INFO2` salt & PBKDF2 iteration negotiation (capped against DoS).
- **Cross-realm referrals (RFC 6806)** — bounded multi-hop `TGS-REQ` traversal + shared thread-safe in-memory TGT & per-host service-ticket cache.
- **RFC 4121 GSS-API context + Wrap/Unwrap** — mutual-auth `AP-REQ`/`AP-REP`, acceptor subkey promotion, RFC 4121 §4.2.4 integrity Wrap/Unwrap with proper `EC` + `RRC` zeroing and `RRC` rotation (verified live against OpenJDK Java JGSS + MIT `krb5kdc`).
- **RFC 4752 `SASL/GSSAPI` security-layer negotiation** — ready for Kafka (`kafka/<host>`), PostgreSQL (`postgres/<host>`), LDAP, HTTP SPNEGO, etc.

---

## Quick Start

Implement [`KdcTransport`] for your socket runtime (TCP RFC 4120 4-byte big-endian length-prefixed framing to port 88 + `sleep`), then drive [`GssapiInitiator`]:

```rust
use std::io;
use std::time::Duration;
use kerberos_gss::{GssapiConfig, GssapiInitiator, KdcTransport};

async fn authenticate<T: KdcTransport>(transport: &T) -> kerberos_gss::Result<()> {
    let config = GssapiConfig::keytab("alice@EXAMPLE.COM", "/etc/security/alice.keytab")
        .with_krb5_conf("/etc/krb5.conf");

    let (mut ctx, ap_req_token) =
        GssapiInitiator::start(transport, &config, "kafka", "broker1.example.com:9093", Duration::from_secs(10))
            .await?;

    // Send `ap_req_token` to peer, read `ap_rep_token` back:
    let _ = (&mut ctx, ap_req_token);
    // ctx.verify_server_ap_rep(&ap_rep_token)?;
    // let client_wrap = ctx.negotiate_security_layer(&server_wrap)?;
    Ok(())
}
```

---

## License

Dual-licensed under either [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE) at your option.
