---
title: "negotiatedTLSProtocolVersion"
path: /documentation/foundation/nsurlsessiontasktransactionmetrics/negotiatedtlsprotocolversion
url: https://developer.apple.com/documentation/foundation/nsurlsessiontasktransactionmetrics/negotiatedtlsprotocolversion
kind: property
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# negotiatedTLSProtocolVersion

*Instance Property*

The TLS protocol version the task negotiated with the endpoint for the connection.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```occ
@property (copy, readonly, nullable) NSNumber * negotiatedTLSProtocolVersion;
```

## Discussion

This value is a 2-byte sequence in host byte order. See [`tls_protocol_version_t`](../../security/tls_protocol_version_t.md) for possible values. If the task didn’t negotiate an encrypted connection, this value is `nil`.

## See Also

### Accessing transaction characteristics

- [`networkProtocolName`](../urlsessiontasktransactionmetrics/networkprotocolname.md) — The network protocol used to fetch the resource.
- [`remoteAddress`](../urlsessiontasktransactionmetrics/remoteaddress.md) — The IP address string of the remote interface for the connection.
- [`remotePort`](remoteport.md) — The port number of the remote interface for the connection.
- [`localAddress`](../urlsessiontasktransactionmetrics/localaddress.md) — The IP address string of the local interface for the connection.
- [`localPort`](localport.md) — The port number of the local interface for the connection.
- [`negotiatedTLSCipherSuite`](negotiatedtlsciphersuite.md) — The TLS cipher suite the task negotiated with the endpoint for the connection.
- [`isCellular`](../urlsessiontasktransactionmetrics/iscellular.md) — A Boolean value that indicates whether the connection operates over a cellular interface.
- [`isExpensive`](../urlsessiontasktransactionmetrics/isexpensive.md) — A Boolean value that indicates whether the connection operates over an expensive interface.
- [`isConstrained`](../urlsessiontasktransactionmetrics/isconstrained.md) — A Boolean value that indicates whether the connection operates over an interface marked as constrained.
- [`isProxyConnection`](../urlsessiontasktransactionmetrics/isproxyconnection.md) — A Boolean value that indicastes whether the task used a proxy connection to fetch the resource.
- [`isReusedConnection`](../urlsessiontasktransactionmetrics/isreusedconnection.md) — A Boolean value that indicates whether the task used a persistent connection to fetch the resource.
- [`isMultipath`](../urlsessiontasktransactionmetrics/ismultipath.md) — A Boolean value that indicates whether the connection uses a successfully negotiated multipath protocol.
- [`resourceFetchType`](../urlsessiontasktransactionmetrics/resourcefetchtype.md) — A value that indicates whether the resource was loaded, pushed, or retrieved from the local cache.
- [`URLSessionTaskMetrics.ResourceFetchType`](../urlsessiontaskmetrics/resourcefetchtype.md) — The manner in which a resource is fetched.
- [`domainResolutionProtocol`](../urlsessiontasktransactionmetrics/domainresolutionprotocol.md) — DNS protocol used for domain resolution.
