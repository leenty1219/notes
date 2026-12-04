---
title: "tlsMinimumSupportedProtocolVersion"
path: /documentation/foundation/urlsessionconfiguration/tlsminimumsupportedprotocolversion
url: https://developer.apple.com/documentation/foundation/urlsessionconfiguration/tlsminimumsupportedprotocolversion
kind: property
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# tlsMinimumSupportedProtocolVersion

*Instance Property*

The minimum TLS protocol version that the client should accept when making connections in this session.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var tlsMinimumSupportedProtocolVersion: tls_protocol_version_t { get set }
```

## See Also

### Setting security policies

- [`tlsMaximumSupportedProtocolVersion`](tlsmaximumsupportedprotocolversion.md) — The maximum TLS protocol version that the client should request when making connections in this session.
- [`urlCredentialStorage`](urlcredentialstorage.md) — A credential store that provides credentials for authentication.
- [`tlsMinimumSupportedProtocol`](tlsminimumsupportedprotocol.md) — The minimum TLS protocol to accept during protocol negotiation. *(deprecated)*
- [`tlsMaximumSupportedProtocol`](tlsmaximumsupportedprotocol.md) — The maximum TLS protocol version that the client should request when making connections in this session. *(deprecated)*
- [`requiresDNSSECValidation`](requiresdnssecvalidation.md)
