---
title: "domainResolutionProtocol"
path: /documentation/foundation/urlsessiontasktransactionmetrics/domainresolutionprotocol
url: https://developer.apple.com/documentation/foundation/urlsessiontasktransactionmetrics/domainresolutionprotocol
kind: property
module: Foundation
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# domainResolutionProtocol

*Instance Property*

DNS protocol used for domain resolution.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
var domainResolutionProtocol: URLSessionTaskMetrics.DomainResolutionProtocol { get }
```

## See Also

### Accessing transaction characteristics

- [`networkProtocolName`](networkprotocolname.md) — The network protocol used to fetch the resource.
- [`remoteAddress`](remoteaddress.md) — The IP address string of the remote interface for the connection.
- [`remotePort`](remoteport.md) — The port number of the remote interface for the connection.
- [`localAddress`](localaddress.md) — The IP address string of the local interface for the connection.
- [`localPort`](localport.md) — The port number of the local interface for the connection.
- [`negotiatedTLSCipherSuite`](negotiatedtlsciphersuite.md) — The TLS cipher suite the task negotiated with the endpoint for the connection.
- [`negotiatedTLSProtocolVersion`](negotiatedtlsprotocolversion.md) — The TLS protocol version the task negotiated with the endpoint for the connection.
- [`isCellular`](iscellular.md) — A Boolean value that indicates whether the connection operates over a cellular interface.
- [`isExpensive`](isexpensive.md) — A Boolean value that indicates whether the connection operates over an expensive interface.
- [`isConstrained`](isconstrained.md) — A Boolean value that indicates whether the connection operates over an interface marked as constrained.
- [`isProxyConnection`](isproxyconnection.md) — A Boolean value that indicastes whether the task used a proxy connection to fetch the resource.
- [`isReusedConnection`](isreusedconnection.md) — A Boolean value that indicates whether the task used a persistent connection to fetch the resource.
- [`isMultipath`](ismultipath.md) — A Boolean value that indicates whether the connection uses a successfully negotiated multipath protocol.
- [`resourceFetchType`](resourcefetchtype.md) — A value that indicates whether the resource was loaded, pushed, or retrieved from the local cache.
- [`URLSessionTaskMetrics.ResourceFetchType`](../urlsessiontaskmetrics/resourcefetchtype.md) — The manner in which a resource is fetched.
