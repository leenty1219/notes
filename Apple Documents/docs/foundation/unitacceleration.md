---
title: "UnitAcceleration"
path: /documentation/foundation/unitacceleration
url: https://developer.apple.com/documentation/foundation/unitacceleration
kind: class
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# UnitAcceleration

*Class*

A unit of measure for acceleration.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class UnitAcceleration
```

## Overview

You typically use instances of [`UnitAcceleration`](unitacceleration.md) to represent specific quantities of acceleration using the [`NSMeasurement`](nsmeasurement.md) class.

### Acceleration

Acceleration is the rate of change of velocity. Acceleration can be expressed by SI derived units in terms of meters per second squared (m/s2).

The [`UnitAcceleration`](unitacceleration.md) class defines its [`baseUnit()`](dimension/baseunit().md) as [`metersPerSecondSquared`](unitacceleration/meterspersecondsquared.md), and provides the following units, which are initialized using [`UnitConverterLinear`](unitconverterlinear.md) converters with the specified coefficients:

| Name | Method | Symbol | Coefficient |
|---|---|---|---|
| Meters Per Second Squared | [`metersPerSecondSquared`](unitacceleration/meterspersecondsquared.md) | m/s² | `1.0` |
| Gravity | [`gravity`](unitacceleration/gravity.md) | g | `9.81` |

## Topics

### Accessing the Base Unit

- [`baseUnit()`](dimension/baseunit().md) — Returns the base unit.

### Accessing Predefined Units

- [`metersPerSecondSquared`](unitacceleration/meterspersecondsquared.md) — Returns the meter per second squared unit of acceleration.
- [`gravity`](unitacceleration/gravity.md) — Returns the gravity unit of acceleration.

## Relationships

### Inherits From

- [`Dimension`](dimension.md) — An abstract class representing a dimensional unit of measure.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Time and Motion

- [`UnitDuration`](unitduration.md) — A unit of measure for a duration of time.
- [`UnitFrequency`](unitfrequency.md) — A unit of measure for frequency.
- [`UnitSpeed`](unitspeed.md) — A unit of measure for speed.
