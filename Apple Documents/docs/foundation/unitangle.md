---
title: "UnitAngle"
path: /documentation/foundation/unitangle
url: https://developer.apple.com/documentation/foundation/unitangle
kind: class
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# UnitAngle

*Class*

A unit of measure for planar angle and rotation.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class UnitAngle
```

## Overview

You typically use instances of [`UnitAngle`](unitangle.md) to represent specific quantities of planar angle using the [`NSMeasurement`](nsmeasurement.md) class.

### Angle

Angle is a quantity of rotation. The SI unit for angle is the radian (rad), which is dimensionless and defined to be the angle subtended by an arc that is equal in length to the radius of a circle. Angle is also commonly expressed in terms of degrees (°) and revolutions (rev).

The [`UnitAngle`](unitangle.md) class defines its [`baseUnit()`](dimension/baseunit().md) as [`degrees`](unitangle/degrees.md), and provides the following units, which are initialized using [`UnitConverterLinear`](unitconverterlinear.md) converters with the specified coefficients:

| Name | Method | Symbol | Definition |
|---|---|---|---|
| Degrees | [`degrees`](unitangle/degrees.md) | ° | `1.0` |
| Arc Minutes | [`arcMinutes`](unitangle/arcminutes.md) | ʹ | `0.016667` |
| Arc Seconds | [`arcSeconds`](unitangle/arcseconds.md) | ʺ | `0.00027778` |
| Radians | [`radians`](unitangle/radians.md) | rad | `57.2958` |
| Gradians | [`gradians`](unitangle/gradians.md) | grad | `0.9` |
| Revolutions | [`revolutions`](unitangle/revolutions.md) | rev | `360` |

## Topics

### Accessing the Base Unit

- [`baseUnit()`](dimension/baseunit().md) — Returns the base unit.

### Accessing Predefined Units

- [`degrees`](unitangle/degrees.md) — The degrees unit of angle.
- [`arcMinutes`](unitangle/arcminutes.md) — The arc minutes unit of angle.
- [`arcSeconds`](unitangle/arcseconds.md) — The arc seconds unit of angle.
- [`radians`](unitangle/radians.md) — The radians unit of angle.
- [`gradians`](unitangle/gradians.md) — The gradians unit of angle.
- [`revolutions`](unitangle/revolutions.md) — The revolutions unit of angle.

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

### Physical Dimension

- [`UnitArea`](unitarea.md) — A unit of measure for area.
- [`UnitLength`](unitlength.md) — A unit of measure for length.
- [`UnitVolume`](unitvolume.md) — A unit of measure for volume.
