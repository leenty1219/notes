---
title: "StreamSOCKSProxyConfiguration"
path: /documentation/foundation/streamsocksproxyconfiguration
url: https://developer.apple.com/documentation/foundation/streamsocksproxyconfiguration
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# StreamSOCKSProxyConfiguration

*Structure*

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct StreamSOCKSProxyConfiguration
```

## Topics

### Type Properties

- [`hostKey`](streamsocksproxyconfiguration/hostkey.md) — Value is an `NSString` object that represents the SOCKS proxy host.
- [`passwordKey`](streamsocksproxyconfiguration/passwordkey.md) — Value is an `NSString` object containing the user’s password.
- [`portKey`](streamsocksproxyconfiguration/portkey.md) — Value is an `NSNumber` object containing an integer that represents the port on which the proxy listens.
- [`userKey`](streamsocksproxyconfiguration/userkey.md) — Value is an `NSString` object containing the user’s name.
- [`versionKey`](streamsocksproxyconfiguration/versionkey.md) — Value is either `NSStreamSOCKSProxyVersion4` or `NSStreamSOCKSProxyVersion5`.

### Initializers

- [`init(rawValue:)`](streamsocksproxyconfiguration/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Constants

- [`Stream.Status`](stream/status.md) — The type declared for the constants listed in doc:stream/stream_status_constants.
- [Stream Status Constants](stream_status_constants.md) — These constants indicate the current status of a stream. They are returned by [`streamStatus`](stream/streamstatus.md).
- [`Stream.Event`](stream/event.md) — Describes the constants that may be sent to the delegate as a bit field in the second parameter of [`stream(_:handle:)`](streamdelegate/stream(__handle_)~0673b4.md) to specify the kind of stream event.
- [`StreamNetworkServiceTypeValue`](streamnetworkservicetypevalue.md) — `NSStream` defines these string constants for specifying the service type of a stream.
- [`StreamSOCKSProxyVersion`](streamsocksproxyversion.md)
- [`StreamSocketSecurityLevel`](streamsocketsecuritylevel.md) — `NSStream` defines these string constants for specifying the secure-socket layer (SSL) security level.
- [`Stream.PropertyKey`](stream/propertykey.md) — `NSStream` defines these string constants as keys for accessing stream properties using [`property(forKey:)`](stream/property(forkey_)~a50f73.md) and setting properties with [`setProperty(_:forKey:)`](stream/setproperty(__forkey_)~4df1aa...
- [`NSStreamSocketSSLErrorDomain`](nsstreamsocketsslerrordomain.md) — The error domain used by `NSError` when reporting SSL errors.
- [`NSStreamSOCKSErrorDomain`](nsstreamsockserrordomain.md) — The error domain used by `NSError` when reporting SOCKS errors.
