---
title: "isCellular"
path: /documentation/foundation/urlsessiontasktransactionmetrics/iscellular
url: https://developer.apple.com/documentation/foundation/urlsessiontasktransactionmetrics/iscellular
kind: property
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# isCellular

*Instance Property*

A Boolean value that indicates whether the connection operates over a cellular interface.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var isCellular: Bool { get }
```

## Discussion

You permit or deny use of cellular interfaces with the [`allowsCellularAccess`](../urlsessionconfiguration/allowscellularaccess.md) property on [`URLSessionConfiguration`](../urlsessionconfiguration.md) or [`allowsCellularAccess`](../urlrequest/allowscellularaccess.md) on [`URLRequest`](../urlrequest.md).

## See Also

### Accessing transaction characteristics

- [`networkProtocolName`](networkprotocolname.md) — The network protocol used to fetch the resource.
- [`remoteAddress`](remoteaddress.md) — The IP address string of the remote interface for the connection.
- [`remotePort`](remoteport.md) — The port number of the remote interface for the connection.
- [`localAddress`](localaddress.md) — The IP address string of the local interface for the connection.
- [`localPort`](localport.md) — The port number of the local interface for the connection.
- [`negotiatedTLSCipherSuite`](negotiatedtlsciphersuite.md) — The TLS cipher suite the task negotiated with the endpoint for the connection.
- [`negotiatedTLSProtocolVersion`](negotiatedtlsprotocolversion.md) — The TLS protocol version the task negotiated with the endpoint for the connection.
- [`isExpensive`](isexpensive.md) — A Boolean value that indicates whether the connection operates over an expensive interface.
- [`isConstrained`](isconstrained.md) — A Boolean value that indicates whether the connection operates over an interface marked as constrained.
- [`isProxyConnection`](isproxyconnection.md) — A Boolean value that indicastes whether the task used a proxy connection to fetch the resource.
- [`isReusedConnection`](isreusedconnection.md) — A Boolean value that indicates whether the task used a persistent connection to fetch the resource.
- [`isMultipath`](ismultipath.md) — A Boolean value that indicates whether the connection uses a successfully negotiated multipath protocol.
- [`resourceFetchType`](resourcefetchtype.md) — A value that indicates whether the resource was loaded, pushed, or retrieved from the local cache.
- [`URLSessionTaskMetrics.ResourceFetchType`](../urlsessiontaskmetrics/resourcefetchtype.md) — The manner in which a resource is fetched.
- [`domainResolutionProtocol`](domainresolutionprotocol.md) — DNS protocol used for domain resolution.
