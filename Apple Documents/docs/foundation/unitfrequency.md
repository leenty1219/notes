---
title: "UnitFrequency"
path: /documentation/foundation/unitfrequency
url: https://developer.apple.com/documentation/foundation/unitfrequency
kind: class
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# UnitFrequency

*Class*

A unit of measure for frequency.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class UnitFrequency
```

## Overview

You typically use instances of [`UnitFrequency`](unitfrequency.md) to represent specific quantities of frequency using the [`NSMeasurement`](nsmeasurement.md) class.

### Frequency

Frequency is a quantity of occurrences for a repeating event over time. The SI unit for frequency is the hertz (Hz), which is a derived as one occurrence per second (`1 Hz = 1 / 1s`).

The [`UnitFrequency`](unitfrequency.md) class defines its [`baseUnit()`](dimension/baseunit().md) as [`hertz`](unitfrequency/hertz.md), and provides the following units, which are initialized using [`UnitConverterLinear`](unitconverterlinear.md) converters with the specified coefficients:

| Name | Method | Symbol | Coefficient |
|---|---|---|---|
| Terahertz | [`terahertz`](unitfrequency/terahertz.md) | THz | `1e12` |
| Gigahertz | [`gigahertz`](unitfrequency/gigahertz.md) | GHz | `1e9` |
| Megahertz | [`megahertz`](unitfrequency/megahertz.md) | MHz | `1000000.0` |
| Kilohertz | [`kilohertz`](unitfrequency/kilohertz.md) | kHz | `1000.0` |
| Hertz | [`hertz`](unitfrequency/hertz.md) | Hz | `1` |
| Millihertz | [`millihertz`](unitfrequency/millihertz.md) | mHz | `0.001` |
| Microhertz | [`microhertz`](unitfrequency/microhertz.md) | µHz | `0.000001` |
| Nanohertz | [`nanohertz`](unitfrequency/nanohertz.md) | nHz | `1e-9` |

## Topics

### Accessing the Base Unit

- [`baseUnit()`](dimension/baseunit().md) — Returns the base unit.

### Accessing Predefined Units

- [`terahertz`](unitfrequency/terahertz.md) — The terahertz unit of frequency.
- [`gigahertz`](unitfrequency/gigahertz.md) — The gigahertz unit of frequency.
- [`megahertz`](unitfrequency/megahertz.md) — The megahertz unit of frequency.
- [`kilohertz`](unitfrequency/kilohertz.md) — The kilohertz unit of frequency.
- [`hertz`](unitfrequency/hertz.md) — The hertz unit of frequency.
- [`millihertz`](unitfrequency/millihertz.md) — The millihertz unit of frequency.
- [`microhertz`](unitfrequency/microhertz.md) — The microhertz unit of frequency.
- [`nanohertz`](unitfrequency/nanohertz.md) — The nanohertz unit of frequency.
- [`framesPerSecond`](unitfrequency/framespersecond.md) — The frames per second unit of frequency.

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
- [`UnitSpeed`](unitspeed.md) — A unit of measure for speed.
