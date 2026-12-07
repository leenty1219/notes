---
title: "kCFStreamSocketSecurityLevelSSLv3"
path: /documentation/corefoundation/kcfstreamsocketsecuritylevelsslv3
url: https://developer.apple.com/documentation/corefoundation/kcfstreamsocketsecuritylevelsslv3
kind: var
module: Core Foundation
platforms: "iOS 2.0+ (deprecated 10.0), iPadOS 2.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.2+ (deprecated 10.12), tvOS (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 3.0)"
---

# kCFStreamSocketSecurityLevelSSLv3

*Global Variable*

Specifies that SSL version 3 be set as the security protocol for a socket stream pair.

**Availability:** iOS 2.0+ (deprecated 10.0), iPadOS 2.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.2+ (deprecated 10.12), tvOS (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 3.0)

```swift
let kCFStreamSocketSecurityLevelSSLv3: CFString
```

## Discussion

If SSL version 3 is not available, specifies that SSL version 2 be set as the security protocol for a socket stream.

## See Also

### Constants

- [`kCFStreamSocketSecurityLevelNone`](kcfstreamsocketsecuritylevelnone.md) — Specifies that no security level be set.
- [`kCFStreamSocketSecurityLevelSSLv2`](kcfstreamsocketsecuritylevelsslv2.md) — Specifies that SSL version 2 be set as the security protocol for a socket stream. *(deprecated)*
- [`kCFStreamSocketSecurityLevelTLSv1`](kcfstreamsocketsecurityleveltlsv1.md) — Specifies that TLS version 1 be set as the security protocol for a socket stream.
- [`kCFStreamSocketSecurityLevelNegotiatedSSL`](kcfstreamsocketsecuritylevelnegotiatedssl.md) — Specifies that the highest level security protocol that can be negotiated be set as the security protocol for a socket stream.
