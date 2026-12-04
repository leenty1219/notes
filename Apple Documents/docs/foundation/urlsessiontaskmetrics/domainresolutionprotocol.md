---
title: "URLSessionTaskMetrics.DomainResolutionProtocol"
path: /documentation/foundation/urlsessiontaskmetrics/domainresolutionprotocol
url: https://developer.apple.com/documentation/foundation/urlsessiontaskmetrics/domainresolutionprotocol
kind: enum
module: Foundation
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# URLSessionTaskMetrics.DomainResolutionProtocol

*Enumeration*

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
enum DomainResolutionProtocol
```

## Topics

### Enumeration Cases

- [`URLSessionTaskMetrics.DomainResolutionProtocol.https`](domainresolutionprotocol/https.md)
- [`URLSessionTaskMetrics.DomainResolutionProtocol.tcp`](domainresolutionprotocol/tcp.md)
- [`URLSessionTaskMetrics.DomainResolutionProtocol.tls`](domainresolutionprotocol/tls.md)
- [`URLSessionTaskMetrics.DomainResolutionProtocol.udp`](domainresolutionprotocol/udp.md)
- [`URLSessionTaskMetrics.DomainResolutionProtocol.unknown`](domainresolutionprotocol/unknown.md)

### Initializers

- [`init(rawValue:)`](domainresolutionprotocol/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing transaction characteristics

- [`networkProtocolName`](../urlsessiontasktransactionmetrics/networkprotocolname.md) — The network protocol used to fetch the resource.
- [`remoteAddress`](../urlsessiontasktransactionmetrics/remoteaddress.md) — The IP address string of the remote interface for the connection.
- [`remotePort`](../urlsessiontasktransactionmetrics/remoteport.md) — The port number of the remote interface for the connection.
- [`localAddress`](../urlsessiontasktransactionmetrics/localaddress.md) — The IP address string of the local interface for the connection.
- [`localPort`](../urlsessiontasktransactionmetrics/localport.md) — The port number of the local interface for the connection.
- [`negotiatedTLSCipherSuite`](../urlsessiontasktransactionmetrics/negotiatedtlsciphersuite.md) — The TLS cipher suite the task negotiated with the endpoint for the connection.
- [`negotiatedTLSProtocolVersion`](../urlsessiontasktransactionmetrics/negotiatedtlsprotocolversion.md) — The TLS protocol version the task negotiated with the endpoint for the connection.
- [`isCellular`](../urlsessiontasktransactionmetrics/iscellular.md) — A Boolean value that indicates whether the connection operates over a cellular interface.
- [`isExpensive`](../urlsessiontasktransactionmetrics/isexpensive.md) — A Boolean value that indicates whether the connection operates over an expensive interface.
- [`isConstrained`](../urlsessiontasktransactionmetrics/isconstrained.md) — A Boolean value that indicates whether the connection operates over an interface marked as constrained.
- [`isProxyConnection`](../urlsessiontasktransactionmetrics/isproxyconnection.md) — A Boolean value that indicastes whether the task used a proxy connection to fetch the resource.
- [`isReusedConnection`](../urlsessiontasktransactionmetrics/isreusedconnection.md) — A Boolean value that indicates whether the task used a persistent connection to fetch the resource.
- [`isMultipath`](../urlsessiontasktransactionmetrics/ismultipath.md) — A Boolean value that indicates whether the connection uses a successfully negotiated multipath protocol.
- [`resourceFetchType`](../urlsessiontasktransactionmetrics/resourcefetchtype.md) — A value that indicates whether the resource was loaded, pushed, or retrieved from the local cache.
- [`URLSessionTaskMetrics.ResourceFetchType`](resourcefetchtype.md) — The manner in which a resource is fetched.
