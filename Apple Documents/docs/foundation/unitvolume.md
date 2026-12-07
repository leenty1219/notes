---
title: "UnitVolume"
path: /documentation/foundation/unitvolume
url: https://developer.apple.com/documentation/foundation/unitvolume
kind: class
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# UnitVolume

*Class*

A unit of measure for volume.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class UnitVolume
```

## Overview

You typically use instances of [`UnitVolume`](unitvolume.md) to represent specific quantities of volume using the [`NSMeasurement`](nsmeasurement.md) class.

### Volume

Volume is a quantity of the extend of matter in three dimensions. The SI accepted unit of volume is the liter (L), which is derived as one cubic decimeter (1 dm3). Volume is also commonly expressed in terms of cubic meters (m3), gallons (gal), and cups (cup).

The [`UnitVolume`](unitvolume.md) class defines its [`baseUnit()`](dimension/baseunit().md) as [`liters`](unitvolume/liters.md), and provides the following units, which are initialized using [`UnitConverterLinear`](unitconverterlinear.md) converters with the specified coefficients:

| Name | Method | Symbol | Coefficient |
|---|---|---|---|
| Megaliters | [`megaliters`](unitvolume/megaliters.md) | ML | `1000000.0` |
| Kiloliters | [`kiloliters`](unitvolume/kiloliters.md) | kL | `1000.0` |
| Liters | [`liters`](unitvolume/liters.md) | L | `1.0` |
| Deciliters | [`deciliters`](unitvolume/deciliters.md) | dL | `0.1` |
| Centiliters | [`centiliters`](unitvolume/centiliters.md) | cL | `0.01` |
| Milliliters | [`milliliters`](unitvolume/milliliters.md) | mL | `0.001` |
| Cubic Kilometers | [`cubicKilometers`](unitvolume/cubickilometers.md) | km³ | `1e12` |
| Cubic Meters | [`cubicMeters`](unitvolume/cubicmeters.md) | m³ | `1000.0` |
| Cubic Decimeters | [`cubicDecimeters`](unitvolume/cubicdecimeters.md) | dm³ | `1.0` |
| Cubic Centimeters | [`cubicCentimeters`](unitvolume/cubiccentimeters.md) | cm³ | `0.001` |
| Cubic Millimeters | [`cubicMillimeters`](unitvolume/cubicmillimeters.md) | mm³ | `0.000001` |
| Cubic Inches | [`cubicInches`](unitvolume/cubicinches.md) | in³ | `0.0163871` |
| Cubic Feet | [`cubicFeet`](unitvolume/cubicfeet.md) | ft³ | `28.3168` |
| Cubic Yards | [`cubicYards`](unitvolume/cubicyards.md) | yd³ | `764.555` |
| Cubic Miles | [`cubicMiles`](unitvolume/cubicmiles.md) | mi³ | `4.168e+12` |
| Acre Feet | [`acreFeet`](unitvolume/acrefeet.md) | af | `1.233e+6` |
| Bushels | [`bushels`](unitvolume/bushels.md) | bsh | `35.2391` |
| Teaspoons | [`teaspoons`](unitvolume/teaspoons.md) | tsp | `0.00492892` |
| Tablespoons | [`tablespoons`](unitvolume/tablespoons.md) | tbsp | `0.0147868` |
| Fluid Ounces | [`fluidOunces`](unitvolume/fluidounces.md) | fl oz | `0.0295735` |
| Cups | [`cups`](unitvolume/cups.md) | cup | `0.24` |
| Pints | [`pints`](unitvolume/pints.md) | pt | `0.473176` |
| Quarts | [`quarts`](unitvolume/quarts.md) | qt | `0.946353` |
| Gallons | [`gallons`](unitvolume/gallons.md) | gal | `3.78541` |
| Imperial Teaspoons | [`imperialTeaspoons`](unitvolume/imperialteaspoons.md) | tsp | `0.00591939` |
| Imperial Tablespoons | [`imperialTablespoons`](unitvolume/imperialtablespoons.md) | tbsp | `0.0177582` |
| Imperial Fluid Ounces | [`imperialFluidOunces`](unitvolume/imperialfluidounces.md) | fl oz | `0.0284131` |
| Imperial Pints | [`imperialPints`](unitvolume/imperialpints.md) | pt | `0.568261` |
| Imperial Quarts | [`imperialQuarts`](unitvolume/imperialquarts.md) | qt | `1.13652` |
| Imperial Gallons | [`imperialGallons`](unitvolume/imperialgallons.md) | gal | `4.54609` |
| Metric Cups | [`metricCups`](unitvolume/metriccups.md) | metric cup | `0.25` |

## Topics

### Accessing the Base Unit

- [`baseUnit()`](dimension/baseunit().md) — Returns the base unit.

### Accessing Predefined Units

- [`megaliters`](unitvolume/megaliters.md) — The megaliters unit of volume.
- [`kiloliters`](unitvolume/kiloliters.md) — The kiloliters unit of volume.
- [`liters`](unitvolume/liters.md) — The liters unit of volume.
- [`deciliters`](unitvolume/deciliters.md) — The deciliters unit of volume.
- [`centiliters`](unitvolume/centiliters.md) — The centiliters unit of volume.
- [`milliliters`](unitvolume/milliliters.md) — The milliliters unit of volume.
- [`cubicKilometers`](unitvolume/cubickilometers.md) — The cubic kilometers unit of volume.
- [`cubicMeters`](unitvolume/cubicmeters.md) — The cubic meters unit of volume.
- [`cubicDecimeters`](unitvolume/cubicdecimeters.md) — The cubic decimeters unit of volume.
- [`cubicCentimeters`](unitvolume/cubiccentimeters.md) — The cubic centimeters unit of volume.
- [`cubicMillimeters`](unitvolume/cubicmillimeters.md) — The cubic millimeters unit of volume.
- [`cubicInches`](unitvolume/cubicinches.md) — The cubic inches unit of volume.
- [`cubicFeet`](unitvolume/cubicfeet.md) — The cubic feet unit of volume.
- [`cubicYards`](unitvolume/cubicyards.md) — The cubic yards unit of volume.
- [`cubicMiles`](unitvolume/cubicmiles.md) — The cubic miles unit of volume.
- [`acreFeet`](unitvolume/acrefeet.md) — The acre feet unit of volume.
- [`bushels`](unitvolume/bushels.md) — The bushels unit of volume.
- [`teaspoons`](unitvolume/teaspoons.md) — The teaspoons unit of volume.
- [`tablespoons`](unitvolume/tablespoons.md) — The tablespoons unit of volume.
- [`fluidOunces`](unitvolume/fluidounces.md) — The fluid ounces unit of volume.
- [`cups`](unitvolume/cups.md) — The cups unit of volume.
- [`pints`](unitvolume/pints.md) — The pints unit of volume.
- [`quarts`](unitvolume/quarts.md) — The quarts unit of volume.
- [`gallons`](unitvolume/gallons.md) — The gallons unit of volume.
- [`imperialTeaspoons`](unitvolume/imperialteaspoons.md) — The imperial teaspoons unit of volume.
- [`imperialTablespoons`](unitvolume/imperialtablespoons.md) — The imperial tablespoons unit of volume.
- [`imperialFluidOunces`](unitvolume/imperialfluidounces.md) — The imperial fluid ounces unit of volume.
- [`imperialPints`](unitvolume/imperialpints.md) — The imperial pints unit of volume.
- [`imperialQuarts`](unitvolume/imperialquarts.md) — The imperial quarts unit of volume.
- [`imperialGallons`](unitvolume/imperialgallons.md) — The imperial gallons unit of volume.
- [`metricCups`](unitvolume/metriccups.md) — The metric cups unit of volume.

### Initializers

- [`init(forLocale:usage:)`](unitvolume/init(forlocale_usage_)~59fef6.md) — Creates a `UnitVolume` which the specified `locale` prefers for the specific `usage`.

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
- [`UnitAngle`](unitangle.md) — A unit of measure for planar angle and rotation.
