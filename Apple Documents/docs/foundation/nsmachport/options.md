---
title: "NSMachPort.Options"
path: /documentation/foundation/nsmachport/options
url: https://developer.apple.com/documentation/foundation/nsmachport/options
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSMachPort.Options

*Structure*

Used to remove access rights to a mach port when the `NSMachPort` object is invalidated or destroyed.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct Options
```

## Topics

### Constants

- [`deallocateReceiveRight`](options/deallocatereceiveright.md) — Remove a receive right when the `NSMachPort` object is invalidated or destroyed.
- [`deallocateSendRight`](options/deallocatesendright.md) — Deallocate a send right when the `NSMachPort` object is invalidated or destroyed.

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
