---
title: "networkProtocolName"
path: /documentation/foundation/urlsessiontasktransactionmetrics/networkprotocolname
url: https://developer.apple.com/documentation/foundation/urlsessiontasktransactionmetrics/networkprotocolname
kind: property
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# networkProtocolName

*Instance Property*

The network protocol used to fetch the resource.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
var networkProtocolName: String? { get }
```

## Discussion

When a proxy is configured and a tunnel connection is established, this attribute returns the value for the tunneled protocol, which is identified by the ALPN Protocol ID Identification Sequence, as per [RFC 7310](https://tools.ietf.org/html/rfc7301). For example:

- If no proxy is used, and HTTP/2 is negotiated, then `h2` is returned.
- If HTTP/1.1 is used with the proxy, and the tunneled connection is HTTP/2, then `h2` is returned.
- If HTTP/1.1 is used with the proxy, and there’s no tunnel, then `http/1.1` is returned.

## See Also

### Accessing transaction characteristics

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
- [`domainResolutionProtocol`](domainresolutionprotocol.md) — DNS protocol used for domain resolution.
