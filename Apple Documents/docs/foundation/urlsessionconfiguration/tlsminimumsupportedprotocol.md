---
title: "tlsMinimumSupportedProtocol"
path: /documentation/foundation/urlsessionconfiguration/tlsminimumsupportedprotocol
url: https://developer.apple.com/documentation/foundation/urlsessionconfiguration/tlsminimumsupportedprotocol
kind: property
module: Foundation
platforms: "iOS 7.0+ (deprecated 27.2), iPadOS 7.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.9+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# tlsMinimumSupportedProtocol

*Instance Property*

The minimum TLS protocol to accept during protocol negotiation.

**Availability:** iOS 7.0+ (deprecated 27.2), iPadOS 7.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.9+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
var tlsMinimumSupportedProtocol: SSLProtocol { get set }
```

## Discussion

This property determines the minimum supported TLS protocol version for tasks within sessions based on this configuration.

## See Also

### Setting security policies

- [`tlsMinimumSupportedProtocolVersion`](tlsminimumsupportedprotocolversion.md) — The minimum TLS protocol version that the client should accept when making connections in this session.
- [`tlsMaximumSupportedProtocolVersion`](tlsmaximumsupportedprotocolversion.md) — The maximum TLS protocol version that the client should request when making connections in this session.
- [`urlCredentialStorage`](urlcredentialstorage.md) — A credential store that provides credentials for authentication.
- [`tlsMaximumSupportedProtocol`](tlsmaximumsupportedprotocol.md) — The maximum TLS protocol version that the client should request when making connections in this session. *(deprecated)*
- [`requiresDNSSECValidation`](requiresdnssecvalidation.md)
