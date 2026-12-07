---
title: "nw_error_domain_posix"
path: /documentation/network/nw_error_domain_posix
url: https://developer.apple.com/documentation/network/nw_error_domain_posix
kind: var
module: Network
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 6.0+"
---

# nw_error_domain_posix

*Global Variable*

A POSIX error, which is used for most network protocol and routing errors.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 6.0+

```swift
var nw_error_domain_posix: nw_error_domain_t { get }
```

## See Also

### Error Domain Constants

- [`nw_error_domain_invalid`](nw_error_domain_invalid.md) — The error is invalid.
- [`nw_error_domain_dns`](nw_error_domain_dns.md) — A DNS error encountered in resolving, browsing, or advertising.
- [`nw_error_domain_tls`](nw_error_domain_tls.md) — A TLS error reported by a TLS connection or listener.
