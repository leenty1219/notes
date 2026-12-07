---
title: "Stream.Event"
path: /documentation/foundation/stream/event
url: https://developer.apple.com/documentation/foundation/stream/event
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# Stream.Event

*Structure*

Describes the constants that may be sent to the delegate as a bit field in the second parameter of [`stream(_:handle:)`](../streamdelegate/stream(__handle_)~0673b4.md) to specify the kind of stream event.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct Event
```

## Topics

### Constants

- [`openCompleted`](event/opencompleted.md) — The open has completed successfully.
- [`hasBytesAvailable`](event/hasbytesavailable.md) — The stream has bytes to be read.
- [`hasSpaceAvailable`](event/hasspaceavailable.md) — The stream can accept bytes for writing.
- [`errorOccurred`](event/erroroccurred.md) — An error has occurred on the stream.
- [`endEncountered`](event/endencountered.md) — The end of the stream has been reached.

### Initializers

- [`init(rawValue:)`](event/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Constants

- [`Stream.Status`](status.md) — The type declared for the constants listed in doc:stream/stream_status_constants.
- [Stream Status Constants](../stream_status_constants.md) — These constants indicate the current status of a stream. They are returned by [`streamStatus`](streamstatus.md).
- [`StreamNetworkServiceTypeValue`](../streamnetworkservicetypevalue.md) — `NSStream` defines these string constants for specifying the service type of a stream.
- [`StreamSOCKSProxyConfiguration`](../streamsocksproxyconfiguration.md)
- [`StreamSOCKSProxyVersion`](../streamsocksproxyversion.md)
- [`StreamSocketSecurityLevel`](../streamsocketsecuritylevel.md) — `NSStream` defines these string constants for specifying the secure-socket layer (SSL) security level.
- [`Stream.PropertyKey`](propertykey.md) — `NSStream` defines these string constants as keys for accessing stream properties using [`property(forKey:)`](property(forkey_)~a50f73.md) and setting properties with [`setProperty(_:forKey:)`](setproperty(__forkey_)~4df1aa.md):
- [`NSStreamSocketSSLErrorDomain`](../nsstreamsocketsslerrordomain.md) — The error domain used by `NSError` when reporting SSL errors.
- [`NSStreamSOCKSErrorDomain`](../nsstreamsockserrordomain.md) — The error domain used by `NSError` when reporting SOCKS errors.
