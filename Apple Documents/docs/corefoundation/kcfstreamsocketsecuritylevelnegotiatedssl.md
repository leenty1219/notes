---
title: "kCFStreamSocketSecurityLevelNegotiatedSSL"
path: /documentation/corefoundation/kcfstreamsocketsecuritylevelnegotiatedssl
url: https://developer.apple.com/documentation/corefoundation/kcfstreamsocketsecuritylevelnegotiatedssl
kind: var
module: Core Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# kCFStreamSocketSecurityLevelNegotiatedSSL

*Global Variable*

Specifies that the highest level security protocol that can be negotiated be set as the security protocol for a socket stream.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
let kCFStreamSocketSecurityLevelNegotiatedSSL: CFString
```

## See Also

### Constants

- [`kCFStreamSocketSecurityLevelNone`](kcfstreamsocketsecuritylevelnone.md) — Specifies that no security level be set.
- [`kCFStreamSocketSecurityLevelSSLv2`](kcfstreamsocketsecuritylevelsslv2.md) — Specifies that SSL version 2 be set as the security protocol for a socket stream. *(deprecated)*
- [`kCFStreamSocketSecurityLevelSSLv3`](kcfstreamsocketsecuritylevelsslv3.md) — Specifies that SSL version 3 be set as the security protocol for a socket stream pair. *(deprecated)*
- [`kCFStreamSocketSecurityLevelTLSv1`](kcfstreamsocketsecurityleveltlsv1.md) — Specifies that TLS version 1 be set as the security protocol for a socket stream.
