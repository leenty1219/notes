---
title: "NSURLAuthenticationMethodClientCertificate"
path: /documentation/foundation/nsurlauthenticationmethodclientcertificate
url: https://developer.apple.com/documentation/foundation/nsurlauthenticationmethodclientcertificate
kind: var
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSURLAuthenticationMethodClientCertificate

*Global Variable*

Use client certificate authentication for this protection space.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let NSURLAuthenticationMethodClientCertificate: String
```

## Discussion

This authentication method can apply to any protocol.

## See Also

### Session-wide authentication challenges

- [`NSURLAuthenticationMethodNegotiate`](nsurlauthenticationmethodnegotiate.md) — Negotiate whether to use Kerberos or NTLM authentication for this protection space.
- [`NSURLAuthenticationMethodNTLM`](nsurlauthenticationmethodntlm.md) — Use NTLM authentication for this protection space.
- [`NSURLAuthenticationMethodServerTrust`](nsurlauthenticationmethodservertrust.md) — Perform server trust authentication (certificate validation) for this protection space.
