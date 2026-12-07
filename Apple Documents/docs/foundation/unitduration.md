---
title: "UnitDuration"
path: /documentation/foundation/unitduration
url: https://developer.apple.com/documentation/foundation/unitduration
kind: class
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# UnitDuration

*Class*

A unit of measure for a duration of time.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class UnitDuration
```

## Overview

You typically use instances of [`UnitDuration`](unitduration.md) to represent specific quantities of planar angle using the [`NSMeasurement`](nsmeasurement.md) class.

### Duration

Duration is a quantity of time. The SI unit for time is the second (sec), which is defined in terms of the radioactivity of a cesium-133 atom. Duration is also commonly expressed in terms of minutes (min) and hours (hr).

> **Note**
>
>  Use the [`NSDateComponents`](nsdatecomponents.md) class to represent quantities of calendrical units, such as days, weeks, months, and years.

The [`UnitDuration`](unitduration.md) class defines its [`baseUnit()`](dimension/baseunit().md) as [`seconds`](unitduration/seconds.md), and provides the following units, which [`UnitConverterLinear`](unitconverterlinear.md) converters initialize with the given coefficients:

| Name | Method | Symbol | Coefficient |
|---|---|---|---|
| Seconds | [`seconds`](unitduration/seconds.md) | sec | `1` |
| Minutes | [`minutes`](unitduration/minutes.md) | min | `60` |
| Hours | [`hours`](unitduration/hours.md) | hr | `3600` |

## Topics

### Accessing the Base Unit

- [`baseUnit()`](dimension/baseunit().md) — Returns the base unit.

### Accessing Predefined Units

- [`hours`](unitduration/hours.md) — The hour unit of duration.
- [`minutes`](unitduration/minutes.md) — The minute unit of duration.
- [`seconds`](unitduration/seconds.md) — The second unit of duration.
- [`milliseconds`](unitduration/milliseconds.md) — The millisecond unit of duration.
- [`microseconds`](unitduration/microseconds.md) — The microsecond unit of duration.
- [`nanoseconds`](unitduration/nanoseconds.md) — The nanosecond unit of duration.
- [`picoseconds`](unitduration/picoseconds.md) — The picosecond unit of duration.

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
- [`UnitFrequency`](unitfrequency.md) — A unit of measure for frequency.
- [`UnitSpeed`](unitspeed.md) — A unit of measure for speed.
