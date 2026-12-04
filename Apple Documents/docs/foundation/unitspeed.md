---
title: "UnitSpeed"
path: /documentation/foundation/unitspeed
url: https://developer.apple.com/documentation/foundation/unitspeed
kind: class
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# UnitSpeed

*Class*

A unit of measure for speed.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class UnitSpeed
```

## Overview

You typically use instances of [`UnitSpeed`](unitspeed.md) to represent specific quantities of speed using the [`NSMeasurement`](nsmeasurement.md) class.

### Speed

Speed is the magnitude of velocity, or the rate of change of position. Speed can be expressed by SI derived units in terms of meters per second (m/s), and is also commonly expressed in terms of kilometers per hour (km/h) and miles per hour (mph).

The [`UnitSpeed`](unitspeed.md) class defines its [`baseUnit()`](dimension/baseunit().md) as [`metersPerSecond`](unitspeed/meterspersecond.md), and provides the following units, which are initialized using [`UnitConverterLinear`](unitconverterlinear.md) converters with the specified coefficients:

| Name | Method | Symbol | Coefficient |
|---|---|---|---|
| Meters Per Second | [`metersPerSecond`](unitspeed/meterspersecond.md) | m/s | `1.0` |
| Kilometers Per Hour | [`kilometersPerHour`](unitspeed/kilometersperhour.md) | km/h | `0.277778` |
| Miles Per Hour | [`milesPerHour`](unitspeed/milesperhour.md) | mph | `0.44704` |
| Knots | [`knots`](unitspeed/knots.md) | kn | `0.514444` |

The base unit is [`metersPerSecond`](unitspeed/meterspersecond.md) and is accessed via [`baseUnit()`](dimension/baseunit().md) on the [`Dimension`](dimension.md) protocol.

## Topics

### Accessing the Base Unit

- [`baseUnit()`](dimension/baseunit().md) — Returns the base unit.

### Accessing Predefined Units

- [`metersPerSecond`](unitspeed/meterspersecond.md) — The meter per second unit of speed.
- [`kilometersPerHour`](unitspeed/kilometersperhour.md) — The kilometers per hour unit of speed.
- [`milesPerHour`](unitspeed/milesperhour.md) — The miles per hour unit of speed.
- [`knots`](unitspeed/knots.md) — The knots unit of speed.

### Initializers

- [`init(forLocale:usage:)`](unitspeed/init(forlocale_usage_)~59fef6.md) — Creates a `UnitSpeed` which the specified `locale` prefers for the specific `usage`.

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

- [`UnitAcceleration`](unitacceleration.md) — A unit of measure for acceleration.
- [`UnitDuration`](unitduration.md) — A unit of measure for a duration of time.
- [`UnitFrequency`](unitfrequency.md) — A unit of measure for frequency.
