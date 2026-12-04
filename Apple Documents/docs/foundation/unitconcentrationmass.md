---
title: "UnitConcentrationMass"
path: /documentation/foundation/unitconcentrationmass
url: https://developer.apple.com/documentation/foundation/unitconcentrationmass
kind: class
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# UnitConcentrationMass

*Class*

A unit of measure for concentration of mass.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class UnitConcentrationMass
```

## Overview

You typically use instances of [`UnitConcentrationMass`](unitconcentrationmass.md) to represent specific quantities of concentration using the [`NSMeasurement`](nsmeasurement.md) class.

### Concentration of Mass

Concentration is the abundance of a constituent within a volume. Concentration can be expressed by SI derived units in terms of kilograms per cubic meter (kg/m3).

The [`UnitConcentrationMass`](unitconcentrationmass.md) class defines its [`baseUnit()`](dimension/baseunit().md) as [`gramsPerLiter`](unitconcentrationmass/gramsperliter.md), and provides the following units, which are initialized using [`UnitConverterLinear`](unitconverterlinear.md) converters with the specified coefficients:

| Name | Method | Symbol | Coefficient |
|---|---|---|---|
| Grams Per Liter | [`gramsPerLiter`](unitconcentrationmass/gramsperliter.md) | g/L | `1` |
| Milligrams Per Deciliter | [`milligramsPerDeciliter`](unitconcentrationmass/milligramsperdeciliter.md) | mg/dL | `0.01` |
| Millimoles Per Liter | [`millimolesPerLiter(withGramsPerMole:)`](unitconcentrationmass/millimolesperliter(withgramspermole_)~9e8811.md) | mmol/L | `18 * gramsPerMole` |

## Topics

### Accessing the Base Unit

- [`baseUnit()`](dimension/baseunit().md) — Returns the base unit.

### Accessing Predefined Units

- [`gramsPerLiter`](unitconcentrationmass/gramsperliter.md) — The grams per liter unit of concentration.
- [`milligramsPerDeciliter`](unitconcentrationmass/milligramsperdeciliter.md) — The milligrams per deciliter unit of concentration.
- [`millimolesPerLiter(withGramsPerMole:)`](unitconcentrationmass/millimolesperliter(withgramspermole_)~9e8811.md) — Returns the millimoles per liter unit with the specified number of grams per mole.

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

### Concentration and Dispersion

- [`UnitDispersion`](unitdispersion.md) — A unit of measure for specific quantities of dispersion.
