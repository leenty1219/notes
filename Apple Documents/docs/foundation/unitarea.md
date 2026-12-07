---
title: "UnitArea"
path: /documentation/foundation/unitarea
url: https://developer.apple.com/documentation/foundation/unitarea
kind: class
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# UnitArea

*Class*

A unit of measure for area.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class UnitArea
```

## Overview

You typically use instances of [`UnitArea`](unitarea.md) to represent specific quantities of area using the [`NSMeasurement`](nsmeasurement.md) class.

### Area

Area is a quantity of extent in two dimensions. Area can be expressed by SI derived units in terms of square meters (m2). Area is also commonly measured in square feet (ft2) and acres (ac).

The [`UnitArea`](unitarea.md) class defines its [`baseUnit()`](dimension/baseunit().md) as [`squareMeters`](unitarea/squaremeters.md), and provides the following units, which are initialized using [`UnitConverterLinear`](unitconverterlinear.md) converters with the specified coefficients:

| Name | Method | Symbol | Coefficient |
|---|---|---|---|
| Square Megameters | [`squareMegameters`](unitarea/squaremegameters.md) | Mm² | `1e12` |
| Square Kilometers | [`squareKilometers`](unitarea/squarekilometers.md) | km² | `1000000.0` |
| Square Meters | [`squareMeters`](unitarea/squaremeters.md) | m² | `1.0` |
| Square Centimeter | [`squareCentimeters`](unitarea/squarecentimeters.md) | cm² | `0.0001` |
| Square Millimeters | [`squareMillimeters`](unitarea/squaremillimeters.md) | mm² | `0.000001` |
| Square Micrometers | [`squareMicrometers`](unitarea/squaremicrometers.md) | µm² | `1e-12` |
| Square Nanometers | [`squareNanometers`](unitarea/squarenanometers.md) | nm² | `1e-18` |
| Square Inches | [`squareInches`](unitarea/squareinches.md) | in² | `0.00064516` |
| Square Feet | [`squareFeet`](unitarea/squarefeet.md) | ft² | `0.092903` |
| Square Yards | [`squareYards`](unitarea/squareyards.md) | yd² | `0.836127` |
| Square Miles | [`squareMiles`](unitarea/squaremiles.md) | mi² | `2.59e+6` |
| Acres | [`acres`](unitarea/acres.md) | ac | `4046.86` |
| Ares | [`ares`](unitarea/ares.md) | a | `100` |
| Hectares | [`hectares`](unitarea/hectares.md) | ha | `10000` |

## Topics

### Accessing the Base Unit

- [`baseUnit()`](dimension/baseunit().md) — Returns the base unit.

### Accessing Predefined Units

- [`squareMegameters`](unitarea/squaremegameters.md) — The square megameters unit of area.
- [`squareKilometers`](unitarea/squarekilometers.md) — The square kilometers unit of area.
- [`squareMeters`](unitarea/squaremeters.md) — The square meters unit of area.
- [`squareCentimeters`](unitarea/squarecentimeters.md) — The square centimeters unit of area.
- [`squareMillimeters`](unitarea/squaremillimeters.md) — The square millimeters unit of area.
- [`squareMicrometers`](unitarea/squaremicrometers.md) — The square micrometers unit of area.
- [`squareNanometers`](unitarea/squarenanometers.md) — The square nanometers unit of area.
- [`squareInches`](unitarea/squareinches.md) — The square inches unit of area.
- [`squareFeet`](unitarea/squarefeet.md) — The square feet unit of area.
- [`squareYards`](unitarea/squareyards.md) — The square yards unit of area.
- [`squareMiles`](unitarea/squaremiles.md) — The square miles unit of area.
- [`acres`](unitarea/acres.md) — The acres unit of area.
- [`ares`](unitarea/ares.md) — The ares unit of area.
- [`hectares`](unitarea/hectares.md) — The hectares unit of area.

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

- [`UnitLength`](unitlength.md) — A unit of measure for length.
- [`UnitVolume`](unitvolume.md) — A unit of measure for volume.
- [`UnitAngle`](unitangle.md) — A unit of measure for planar angle and rotation.
