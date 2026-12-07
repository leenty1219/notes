---
title: "NSURLAuthenticationMethodServerTrust"
path: /documentation/foundation/nsurlauthenticationmethodservertrust
url: https://developer.apple.com/documentation/foundation/nsurlauthenticationmethodservertrust
kind: var
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSURLAuthenticationMethodServerTrust

*Global Variable*

Perform server trust authentication (certificate validation) for this protection space.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let NSURLAuthenticationMethodServerTrust: String
```

## Mentioned in

- [Performing manual server trust authentication](performing-manual-server-trust-authentication.md)

## Discussion

This authentication method can apply to any protocol, and is most commonly used for overriding SSL and TLS chain validation.

To learn more, read [Overriding TLS Chain Validation Correctly](https://developer.apple.com/library/archive/documentation/NetworkingInternet/Conceptual/NetworkingTopics/Articles/OverridingSSLChainValidationCorrectly.html#//apple_ref/doc/uid/TP40012544).

## See Also

### Session-wide authentication challenges

- [`NSURLAuthenticationMethodClientCertificate`](nsurlauthenticationmethodclientcertificate.md) — Use client certificate authentication for this protection space.
- [`NSURLAuthenticationMethodNegotiate`](nsurlauthenticationmethodnegotiate.md) — Negotiate whether to use Kerberos or NTLM authentication for this protection space.
- [`NSURLAuthenticationMethodNTLM`](nsurlauthenticationmethodntlm.md) — Use NTLM authentication for this protection space.
