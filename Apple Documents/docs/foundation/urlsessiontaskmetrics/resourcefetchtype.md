---
title: "URLSessionTaskMetrics.ResourceFetchType"
path: /documentation/foundation/urlsessiontaskmetrics/resourcefetchtype
url: https://developer.apple.com/documentation/foundation/urlsessiontaskmetrics/resourcefetchtype
kind: enum
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# URLSessionTaskMetrics.ResourceFetchType

*Enumeration*

The manner in which a resource is fetched.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
enum ResourceFetchType
```

## Topics

### Fetch types

- [`URLSessionTaskMetrics.ResourceFetchType.unknown`](resourcefetchtype/unknown.md) — The manner in which the resource was fetched could not be determined.
- [`URLSessionTaskMetrics.ResourceFetchType.networkLoad`](resourcefetchtype/networkload.md) — The resource was loaded over the network.
- [`URLSessionTaskMetrics.ResourceFetchType.serverPush`](resourcefetchtype/serverpush.md) — The resource was pushed by the server to the client. *(deprecated)*
- [`URLSessionTaskMetrics.ResourceFetchType.localCache`](resourcefetchtype/localcache.md) — The resource was retrieved from the local storage.

### Initializers

- [`init(rawValue:)`](resourcefetchtype/init(rawvalue_)~856649.md)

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
- [`domainResolutionProtocol`](../urlsessiontasktransactionmetrics/domainresolutionprotocol.md) — DNS protocol used for domain resolution.
