---
title: "assumesHTTP3Capable"
path: /documentation/foundation/urlrequest/assumeshttp3capable
url: https://developer.apple.com/documentation/foundation/urlrequest/assumeshttp3capable
kind: property
module: Foundation
platforms: "iOS 14.5+, iPadOS 14.5+, Mac Catalyst 14.5+, macOS 11.3+, tvOS 14.5+, visionOS 1.0+, watchOS 7.4+"
---

# assumesHTTP3Capable

*Instance Property*

`true` if server endpoint is known to support HTTP/3. Enables QUIC racing without HTTP/3 service discovery. Defaults to `false`. The default may be `true` in a future OS update.

**Availability:** iOS 14.5+, iPadOS 14.5+, Mac Catalyst 14.5+, macOS 11.3+, tvOS 14.5+, visionOS 1.0+, watchOS 7.4+

```swift
var assumesHTTP3Capable: Bool { get set }
```

## See Also

### Controlling request behavior

- [`timeoutInterval`](timeoutinterval.md) — The timeout interval of the request.
- [`httpShouldHandleCookies`](httpshouldhandlecookies.md) — A Boolean value indicating whether cookies will be sent with and set for this request.
- [`httpShouldUsePipelining`](httpshouldusepipelining.md) — A Boolean value indicating whether the request should transmit before the previous response is received. *(deprecated)*
- [`allowsCellularAccess`](allowscellularaccess.md) — A Boolean value indicating whether the request is allowed to use the built-in cellular radios to satisfy the request.
- [`allowsPersistentDNS`](allowspersistentdns.md) — `true` if the request is allowed to store and use DNS answers, potentially beyond TTL expiry, in a persistent per-process cache, `false` otherwise. Defaults to `false`. This should only be set to `true` for hostnames whose resolutions ar...
- [`cookiePartitionIdentifier`](cookiepartitionidentifier.md)
- [`requiresDNSSECValidation`](requiresdnssecvalidation.md) — `true` if the request is required to do DNSSEC validation during DNS lookup. `false` otherwise. Defaults to `false`.
