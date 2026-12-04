---
title: "tlsMaximumSupportedProtocol"
path: /documentation/foundation/urlsessionconfiguration/tlsmaximumsupportedprotocol
url: https://developer.apple.com/documentation/foundation/urlsessionconfiguration/tlsmaximumsupportedprotocol
kind: property
module: Foundation
platforms: "iOS 7.0+ (deprecated 27.2), iPadOS 7.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.9+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# tlsMaximumSupportedProtocol

*Instance Property*

The maximum TLS protocol version that the client should request when making connections in this session.

**Availability:** iOS 7.0+ (deprecated 27.2), iPadOS 7.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.9+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
var tlsMaximumSupportedProtocol: SSLProtocol { get set }
```

## Discussion

This property determines the maximum supported TLS protocol version for tasks within sessions based on this configuration.

## See Also

### Setting security policies

- [`tlsMinimumSupportedProtocolVersion`](tlsminimumsupportedprotocolversion.md) — The minimum TLS protocol version that the client should accept when making connections in this session.
- [`tlsMaximumSupportedProtocolVersion`](tlsmaximumsupportedprotocolversion.md) — The maximum TLS protocol version that the client should request when making connections in this session.
- [`urlCredentialStorage`](urlcredentialstorage.md) — A credential store that provides credentials for authentication.
- [`tlsMinimumSupportedProtocol`](tlsminimumsupportedprotocol.md) — The minimum TLS protocol to accept during protocol negotiation. *(deprecated)*
- [`requiresDNSSECValidation`](requiresdnssecvalidation.md)
