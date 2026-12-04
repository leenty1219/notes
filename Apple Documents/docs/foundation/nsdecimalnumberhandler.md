---
title: "NSDecimalNumberHandler"
path: /documentation/foundation/nsdecimalnumberhandler
url: https://developer.apple.com/documentation/foundation/nsdecimalnumberhandler
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSDecimalNumberHandler

*Class*

A class that adopts the decimal number behaviors protocol.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSDecimalNumberHandler
```

## Overview

This class allows you to set the way an [`NSDecimalNumber`](nsdecimalnumber.md) object rounds off and handles errors, without having to create a custom class.

You can use an instance of this class as an argument to any of the [`NSDecimalNumber`](nsdecimalnumber.md) methods that end with `...Behavior:`. If you don’t think you need special behavior, you probably don’t need this class—it is likely that [`NSDecimalNumber`](nsdecimalnumber.md)’s default behavior will suit your needs.

For more information, see the [`NSDecimalNumberBehaviors`](nsdecimalnumberbehaviors.md) protocol specification.

## Topics

### Creating a Decimal Number Handler

- [`default`](nsdecimalnumberhandler/default.md) — Returns the default instance of `NSDecimalNumberHandler`.

### Initializing a decimal number handler

- [`init(roundingMode:scale:raiseOnExactness:raiseOnOverflow:raiseOnUnderflow:raiseOnDivideByZero:)`](nsdecimalnumberhandler/init(roundingmode_scale_raiseonexactness_raiseonoverflow_raiseonunderflow_raiseondividebyzero_)~f9b284.md) — Returns an `NSDecimalNumberHandler` object initialized so it behaves as specified by the method’s arguments.

### Initializers

- [`init(coder:)`](nsdecimalnumberhandler/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSDecimalNumberBehaviors`](nsdecimalnumberbehaviors.md) — A protocol that declares three methods that control the discretionary aspects of working with decimal numbers.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring Rounding Behavior

- [`roundingBehavior`](numberformatter/roundingbehavior.md) — The rounding behavior used by the receiver.
- [`roundingIncrement`](numberformatter/roundingincrement.md) — The rounding increment used by the receiver.
- [`roundingMode`](numberformatter/roundingmode-swift.property.md) — The rounding mode used by the receiver.
