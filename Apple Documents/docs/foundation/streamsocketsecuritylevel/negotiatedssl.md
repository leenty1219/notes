---
title: "negotiatedSSL"
path: /documentation/foundation/streamsocketsecuritylevel/negotiatedssl
url: https://developer.apple.com/documentation/foundation/streamsocketsecuritylevel/negotiatedssl
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# negotiatedSSL

*Type Property*

Specifies that the highest level security protocol that can be negotiated be set as the security protocol for a socket stream.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let negotiatedSSL: StreamSocketSecurityLevel
```

## See Also

### Type Properties

- [`none`](none.md) — Specifies that no security level be set for a socket stream.
- [`ssLv2`](sslv2.md) — Specifies that SSL version 2 be set as the security protocol for a socket stream.
- [`ssLv3`](sslv3.md) — Specifies that SSL version 3 be set as the security protocol for a socket stream.
- [`tlSv1`](tlsv1.md) — Specifies that TLS version 1 be set as the security protocol for a socket stream.
