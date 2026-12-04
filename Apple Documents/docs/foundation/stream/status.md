---
title: "Stream.Status"
path: /documentation/foundation/stream/status
url: https://developer.apple.com/documentation/foundation/stream/status
kind: enum
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# Stream.Status

*Enumeration*

The type declared for the constants listed in doc:stream/stream_status_constants.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum Status
```

## Topics

### Enumeration Cases

- [`Stream.Status.atEnd`](status/atend.md) — There is no more data to read, or no more data can be written to the stream. When this status is returned, the stream is in a “non-blocking” mode and no data are available.
- [`Stream.Status.closed`](status/closed.md) — The stream is closed ([`close()`](close().md) has been called on it).
- [`Stream.Status.error`](status/error.md) — The remote end of the connection can’t be contacted, or the connection has been severed for some other reason.
- [`Stream.Status.notOpen`](status/notopen.md) — The stream is not open for reading or writing. This status is returned before the underlying call to open a stream but after it’s been created.
- [`Stream.Status.open`](status/open.md) — The stream is open, but no reading or writing is occurring.
- [`Stream.Status.opening`](status/opening.md) — The stream is in the process of being opened for reading or for writing. For network streams, this status might include the time after the stream was opened, but while network DNS resolution is happening.
- [`Stream.Status.reading`](status/reading.md) — Data is being read from the stream. This status would be returned if code on another thread were to call [`streamStatus`](streamstatus.md) on the stream while a [`read(_:maxLength:)`](../inputstream/read(__maxlength_)~f7c3f6.md) call ([`...
- [`Stream.Status.writing`](status/writing.md) — Data is being written to the stream. This status would be returned if code on another thread were to call [`streamStatus`](streamstatus.md) on the stream while a [`write(_:maxLength:)`](../outputstream/write(__maxlength_)~67d4c4.md) call...

### Initializers

- [`init(rawValue:)`](status/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Constants

- [Stream Status Constants](../stream_status_constants.md) — These constants indicate the current status of a stream. They are returned by [`streamStatus`](streamstatus.md).
- [`Stream.Event`](event.md) — Describes the constants that may be sent to the delegate as a bit field in the second parameter of [`stream(_:handle:)`](../streamdelegate/stream(__handle_)~0673b4.md) to specify the kind of stream event.
- [`StreamNetworkServiceTypeValue`](../streamnetworkservicetypevalue.md) — `NSStream` defines these string constants for specifying the service type of a stream.
- [`StreamSOCKSProxyConfiguration`](../streamsocksproxyconfiguration.md)
- [`StreamSOCKSProxyVersion`](../streamsocksproxyversion.md)
- [`StreamSocketSecurityLevel`](../streamsocketsecuritylevel.md) — `NSStream` defines these string constants for specifying the secure-socket layer (SSL) security level.
- [`Stream.PropertyKey`](propertykey.md) — `NSStream` defines these string constants as keys for accessing stream properties using [`property(forKey:)`](property(forkey_)~a50f73.md) and setting properties with [`setProperty(_:forKey:)`](setproperty(__forkey_)~4df1aa.md):
- [`NSStreamSocketSSLErrorDomain`](../nsstreamsocketsslerrordomain.md) — The error domain used by `NSError` when reporting SSL errors.
- [`NSStreamSOCKSErrorDomain`](../nsstreamsockserrordomain.md) — The error domain used by `NSError` when reporting SOCKS errors.
