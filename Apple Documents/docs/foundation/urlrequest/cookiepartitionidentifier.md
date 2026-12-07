---
title: "cookiePartitionIdentifier"
path: /documentation/foundation/urlrequest/cookiepartitionidentifier
url: https://developer.apple.com/documentation/foundation/urlrequest/cookiepartitionidentifier
kind: property
module: Foundation
platforms: "iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+, macOS 15.2+, tvOS 18.2+, visionOS 2.2+, watchOS 11.2+"
---

# cookiePartitionIdentifier

*Instance Property*

**Availability:** iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+, macOS 15.2+, tvOS 18.2+, visionOS 2.2+, watchOS 11.2+

```swift
var cookiePartitionIdentifier: String? { get set }
```

## See Also

### Controlling request behavior

- [`timeoutInterval`](timeoutinterval.md) — The timeout interval of the request.
- [`httpShouldHandleCookies`](httpshouldhandlecookies.md) — A Boolean value indicating whether cookies will be sent with and set for this request.
- [`httpShouldUsePipelining`](httpshouldusepipelining.md) — A Boolean value indicating whether the request should transmit before the previous response is received. *(deprecated)*
- [`allowsCellularAccess`](allowscellularaccess.md) — A Boolean value indicating whether the request is allowed to use the built-in cellular radios to satisfy the request.
- [`allowsPersistentDNS`](allowspersistentdns.md) — `true` if the request is allowed to store and use DNS answers, potentially beyond TTL expiry, in a persistent per-process cache, `false` otherwise. Defaults to `false`. This should only be set to `true` for hostnames whose resolutions ar...
- [`assumesHTTP3Capable`](assumeshttp3capable.md) — `true` if server endpoint is known to support HTTP/3. Enables QUIC racing without HTTP/3 service discovery. Defaults to `false`. The default may be `true` in a future OS update.
- [`requiresDNSSECValidation`](requiresdnssecvalidation.md) — `true` if the request is required to do DNSSEC validation during DNS lookup. `false` otherwise. Defaults to `false`.
