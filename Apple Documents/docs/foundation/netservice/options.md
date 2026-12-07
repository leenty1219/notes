---
title: "NetService.Options"
path: /documentation/foundation/netservice/options
url: https://developer.apple.com/documentation/foundation/netservice/options
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+"
---

# NetService.Options

*Structure*

These constants specify options for a network service.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+

```swift
struct Options
```

## Topics

### Constants

- [`noAutoRename`](options/noautorename.md) — Specifies that the network service should not rename itself in the event of a name collision.
- [`listenForConnections`](options/listenforconnections.md)

### Initializers

- [`init(rawValue:)`](options/init(rawvalue_)~856649.md)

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

- [NSNetServices Errors](../nsnetservices-errors.md) — If an error occurs, the delegate error-handling methods return a dictionary with the following keys.
- [`NetService.ErrorCode`](errorcode-swift.enum.md) — These constants identify errors that can occur when accessing net services.
