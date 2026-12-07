---
title: "tlsMaximumSupportedProtocolVersion"
path: /documentation/foundation/urlsessionconfiguration/tlsmaximumsupportedprotocolversion
url: https://developer.apple.com/documentation/foundation/urlsessionconfiguration/tlsmaximumsupportedprotocolversion
kind: property
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# tlsMaximumSupportedProtocolVersion

*Instance Property*

The maximum TLS protocol version that the client should request when making connections in this session.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var tlsMaximumSupportedProtocolVersion: tls_protocol_version_t { get set }
```

## See Also

### Setting security policies

- [`tlsMinimumSupportedProtocolVersion`](tlsminimumsupportedprotocolversion.md) — The minimum TLS protocol version that the client should accept when making connections in this session.
- [`urlCredentialStorage`](urlcredentialstorage.md) — A credential store that provides credentials for authentication.
- [`tlsMinimumSupportedProtocol`](tlsminimumsupportedprotocol.md) — The minimum TLS protocol to accept during protocol negotiation. *(deprecated)*
- [`tlsMaximumSupportedProtocol`](tlsmaximumsupportedprotocol.md) — The maximum TLS protocol version that the client should request when making connections in this session. *(deprecated)*
- [`requiresDNSSECValidation`](requiresdnssecvalidation.md)
