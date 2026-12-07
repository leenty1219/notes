---
title: "Stream.PropertyKey"
path: /documentation/foundation/stream/propertykey
url: https://developer.apple.com/documentation/foundation/stream/propertykey
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# Stream.PropertyKey

*Structure*

`NSStream` defines these string constants as keys for accessing stream properties using [`property(forKey:)`](property(forkey_)~a50f73.md) and setting properties with [`setProperty(_:forKey:)`](setproperty(__forkey_)~4df1aa.md):

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct PropertyKey
```

## Topics

### Type Properties

- [`dataWrittenToMemoryStreamKey`](propertykey/datawrittentomemorystreamkey.md) — Value is an `NSData` instance containing the data written to a memory stream.
- [`fileCurrentOffsetKey`](propertykey/filecurrentoffsetkey.md) — Value is an `NSNumber` object containing the current absolute offset of the stream.
- [`networkServiceType`](propertykey/networkservicetype.md) — The type of service for the stream. Providing the service type allows the system to properly handle certain attributes of the stream, including routing and suspension behavior. Most streams do not need to set this property. See `Stream S...
- [`socketSecurityLevelKey`](propertykey/socketsecuritylevelkey.md)
- [`socksProxyConfigurationKey`](propertykey/socksproxyconfigurationkey.md) — Value is an `NSDictionary` object containing SOCKS proxy configuration information.

### Initializers

- [`init(_:)`](propertykey/init(__)~00a2b9.md)
- [`init(rawValue:)`](propertykey/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Constants

- [`Stream.Status`](status.md) — The type declared for the constants listed in doc:stream/stream_status_constants.
- [Stream Status Constants](../stream_status_constants.md) — These constants indicate the current status of a stream. They are returned by [`streamStatus`](streamstatus.md).
- [`Stream.Event`](event.md) — Describes the constants that may be sent to the delegate as a bit field in the second parameter of [`stream(_:handle:)`](../streamdelegate/stream(__handle_)~0673b4.md) to specify the kind of stream event.
- [`StreamNetworkServiceTypeValue`](../streamnetworkservicetypevalue.md) — `NSStream` defines these string constants for specifying the service type of a stream.
- [`StreamSOCKSProxyConfiguration`](../streamsocksproxyconfiguration.md)
- [`StreamSOCKSProxyVersion`](../streamsocksproxyversion.md)
- [`StreamSocketSecurityLevel`](../streamsocketsecuritylevel.md) — `NSStream` defines these string constants for specifying the secure-socket layer (SSL) security level.
- [`NSStreamSocketSSLErrorDomain`](../nsstreamsocketsslerrordomain.md) — The error domain used by `NSError` when reporting SSL errors.
- [`NSStreamSOCKSErrorDomain`](../nsstreamsockserrordomain.md) — The error domain used by `NSError` when reporting SOCKS errors.
