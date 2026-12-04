---
title: "UnitPressure"
path: /documentation/foundation/unitpressure
url: https://developer.apple.com/documentation/foundation/unitpressure
kind: class
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# UnitPressure

*Class*

A unit of measure for pressure.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class UnitPressure
```

## Overview

You typically use instances of [`UnitPressure`](unitpressure.md) to represent specific quantities of pressure using the [`NSMeasurement`](nsmeasurement.md) class.

### Pressure

Pressure is the normal force over a surface. The SI unit for pressure is the pascal (Pa), which is derived as one newton of force over one square meter (`1 Pa = 1 N / 1 m`2).

The [`UnitPressure`](unitpressure.md) class defines its [`baseUnit()`](dimension/baseunit().md) as [`newtonsPerMetersSquared`](unitpressure/newtonspermeterssquared.md) and provides the following units, which [`UnitConverterLinear`](unitconverterlinear.md) converters initialize with the given coefficients:

| Name | Method | Symbol | Definition |
|---|---|---|---|
| Newtons Per Meter Squared (Equivalent to Pascals) | [`newtonsPerMetersSquared`](unitpressure/newtonspermeterssquared.md) | N/m² | `1.0` |
| Gigapascals | [`gigapascals`](unitpressure/gigapascals.md) | GPa | `1e9` |
| Megapascals | [`megapascals`](unitpressure/megapascals.md) | MPa | `1000000.0` |
| Kilopascals | [`kilopascals`](unitpressure/kilopascals.md) | kPa | `1000.0` |
| Hectopascals | [`hectopascals`](unitpressure/hectopascals.md) | hPa | `100.0` |
| Inches of Mercury | [`inchesOfMercury`](unitpressure/inchesofmercury.md) | inHg | `3386.39` |
| Bars | [`bars`](unitpressure/bars.md) | bar | `100000` |
| Millibars | [`millibars`](unitpressure/millibars.md) | mbar | `100` |
| Millimeters of Mercury | [`millimetersOfMercury`](unitpressure/millimetersofmercury.md) | mmHg | `133.322` |
| Pounds Per Square Inch | [`poundsForcePerSquareInch`](unitpressure/poundsforcepersquareinch.md) | psi | `6894.76` |

## Topics

### Accessing the Base Unit

- [`baseUnit()`](dimension/baseunit().md) — Returns the base unit.

### Accessing Predefined Units

- [`gigapascals`](unitpressure/gigapascals.md) — The gigapascals unit of pressure.
- [`megapascals`](unitpressure/megapascals.md) — The megapascals unit of pressure.
- [`kilopascals`](unitpressure/kilopascals.md) — The kilopascals unit of pressure.
- [`hectopascals`](unitpressure/hectopascals.md) — The hectopascals unit of pressure.
- [`inchesOfMercury`](unitpressure/inchesofmercury.md) — The inches of mercury unit of pressure.
- [`bars`](unitpressure/bars.md) — The bars unit of pressure.
- [`millibars`](unitpressure/millibars.md) — The millibars unit of pressure.
- [`millimetersOfMercury`](unitpressure/millimetersofmercury.md) — The millimeters of mercury unit of pressure.
- [`newtonsPerMetersSquared`](unitpressure/newtonspermeterssquared.md) — The newtons per square meter unit of pressure.
- [`poundsForcePerSquareInch`](unitpressure/poundsforcepersquareinch.md) — The pounds per square inch unit of pressure.

### Initializers

- [`init(forLocale:usage:)`](unitpressure/init(forlocale_usage_)~59fef6.md) — Creates a `UnitPressure` which the specified `locale` prefers for the specific `usage`.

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

### Mass, Weight, and Force

- [`UnitMass`](unitmass.md) — A unit of measure for mass.
