---
title: "HKUnit"
path: /documentation/healthkit/hkunit
url: https://developer.apple.com/documentation/healthkit/hkunit
kind: class
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKUnit

*Class*

A class for managing the units of measure within HealthKit.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
class HKUnit
```

## Mentioned in

- [Defining and converting units and quantities](defining-and-converting-units-and-quantities.md)

## Overview

The unit class supports most standard SI units (meters, seconds, and grams), SI units with prefixes (centimeters, milliseconds and kilograms) and equivalent non-SI units (feet, minutes, and pounds). HealthKit also supports creating complex units by mathematically combining existing units.

You use units when working with HealthKit quantities. Quantities store both the value (as a `double` data type) and its corresponding unit. You can then request the value from the quantity in any compatible units. For more information on working with quantities, see [`HKQuantity`](hkquantity.md).

> **Note**
>
> Number formatters that use units (for example, [`EnergyFormatter`](../foundation/energyformatter.md), [`LengthFormatter`](../foundation/lengthformatter.md), and [`MassFormatter`](../foundation/massformatter.md)) use a custom enumeration to specify their units. For example, the [`EnergyFormatter`](../foundation/energyformatter.md) class uses the [`EnergyFormatter.Unit`](../foundation/energyformatter/unit.md) enum. The [`HKUnit`](hkunit.md) class provides several methods to translate between the formatter enumerations and the HealthKit units. For more information, see Working with formatter units.

### Using Units

As with many HealthKit classes, don’t subclass the [`HKUnit`](hkunit.md) class.

The `HKUnit` class is implemented using a facade design pattern. It uses custom subclasses to represent instances of the different unit types. For example, the [`second()`](hkunit/second().md) convenience method actually returns an instance of the private `HKTimeUnit` subclass.

Additionally, the unit class uses a single unit instance to represent all copies of the same unit in your app, wherever possible. For example, two calls to the [`second()`](hkunit/second().md) method return the same unit object. This helps reduce the amount of memory used by unit instances.

## Topics

### Working with units

- [`init(from:)`](hkunit/init(from_)-9qont~8920cc.md) — Returns the unit instance described by the provided string.
- [`unitString`](hkunit/unitstring.md) — A string representation of the unit object.
- [`isNull()`](hkunit/isnull().md) — Returns a Boolean value indicating whether the unit is null.

### Working with formatter units

- [`energyFormatterUnit(from:)`](hkunit/energyformatterunit(from_)~3e907b.md) — Converts a HealthKit unit object into a corresponding energy formatter enumeration value.
- [`init(from:)`](hkunit/init(from_)-1j1pq~d14399.md) — Converts an energy formatter enumeration value into a corresponding HealthKit unit object.
- [`lengthFormatterUnit(from:)`](hkunit/lengthformatterunit(from_)~b6896a.md) — Converts a HealthKit unit object into a corresponding length formatter enumeration value.
- [`init(from:)`](hkunit/init(from_)-55e1u~60dee7.md) — Converts a length formatter enumeration value into a corresponding HealthKit object.
- [`massFormatterUnit(from:)`](hkunit/massformatterunit(from_)~199365.md) — Converts a HealthKit unit object into a corresponding mass formatter enumeration value.
- [`init(from:)`](hkunit/init(from_)-7h2li~706e52.md) — Converts a mass formatter enumeration value into a corresponding HealthKit unit object.

### Constructing mass units

- [`gram()`](hkunit/gram().md) — Returns a HealthKit unit for measuring mass in grams.
- [`gramUnit(with:)`](hkunit/gramunit(with_)~42ddb5.md) — Returns a HealthKit unit for measuring mass, using gram units with the provided prefix.
- [`ounce()`](hkunit/ounce().md) — Returns a HealthKit unit for measuring mass in ounces.
- [`pound()`](hkunit/pound().md) — Returns a HealthKit unit for measuring mass in pounds.
- [`stone()`](hkunit/stone().md) — Returns a HealthKit unit for measuring mass in stones.
- [`moleUnit(withMolarMass:)`](hkunit/moleunit(withmolarmass_)~57b483.md) — Returns a HealthKit unit for measuring mass in moles for a given molar mass.
- [`moleUnit(with:molarMass:)`](hkunit/moleunit(with_molarmass_)~2166ac.md) — Returns a HealthKit unit for measuring mass in moles, with the given prefix and molar mass.
- [`HKUnitMolarMassBloodGlucose`](hkunitmolarmassbloodglucose.md) — The molecular mass of blood glucose, typically used to create mole units for blood glucose.

### Constructing length units

- [`meter()`](hkunit/meter().md) — Returns a HealthKit unit for measuring length in meters.
- [`meterUnit(with:)`](hkunit/meterunit(with_)~728161.md) — Returns a HealthKit unit for measuring length, using meter units with the provided prefix.
- [`inch()`](hkunit/inch().md) — Returns a HealthKit unit for measuring length in inches.
- [`foot()`](hkunit/foot().md) — Returns a HealthKit unit for measuring length in feet.
- [`yard()`](hkunit/yard().md) — Returns a HealthKit unit for measuring length in yards.
- [`mile()`](hkunit/mile().md) — Returns a HealthKit unit for measuring length in miles.

### Constructing volume units

- [`liter()`](hkunit/liter().md) — Returns a HealthKit unit for measuring volume in liters.
- [`literUnit(with:)`](hkunit/literunit(with_)~126569.md) — Returns a HealthKit unit for measuring volume, using liter units with the provided prefix.
- [`fluidOunceUS()`](hkunit/fluidounceus().md) — Returns a HealthKit unit for measuring volume in US fluid ounces.
- [`fluidOunceImperial()`](hkunit/fluidounceimperial().md) — Returns a HealthKit unit for measuring volume in imperial fluid ounces.
- [`cupUS()`](hkunit/cupus().md) — Returns a HealthKit unit for measuring volume in US cups.
- [`cupImperial()`](hkunit/cupimperial().md) — Returns a HealthKit unit for measuring volume in imperial cups.
- [`pintUS()`](hkunit/pintus().md) — Returns a HealthKit unit for measuring volume in US pints.
- [`pintImperial()`](hkunit/pintimperial().md) — Returns a HealthKit unit for measuring volume in imperial pints.

### Constructing pressure units

- [`pascal()`](hkunit/pascal().md) — Returns a HealthKit unit for measuring pressure in pascals.
- [`pascalUnit(with:)`](hkunit/pascalunit(with_)~11bdd1.md) — Returns a HealthKit unit for measuring pressure, using pascal units with the provided prefix.
- [`millimeterOfMercury()`](hkunit/millimeterofmercury().md) — Returns a HealthKit unit for measuring pressure in millimeters of mercury.
- [`inchesOfMercury()`](hkunit/inchesofmercury().md) — Returns a HealthKit unit for measuring pressure in inches of mercury.
- [`centimeterOfWater()`](hkunit/centimeterofwater().md) — Returns a HealthKit unit for measuring pressure in centimeters of water.
- [`atmosphere()`](hkunit/atmosphere().md) — Returns a HealthKit unit for measuring pressure in atmospheres.
- [`decibelAWeightedSoundPressureLevel()`](hkunit/decibelaweightedsoundpressurelevel().md) — Returns a HealthKit unit for measuring the difference between the local pressure and the ambient atmospheric pressure caused by sound.

### Constructing time units

- [`second()`](hkunit/second().md) — Returns a HealthKit unit for measuring time in seconds.
- [`secondUnit(with:)`](hkunit/secondunit(with_)~d0ebe5.md) — Returns a HealthKit unit for measuring time, using second units with the provided prefix.
- [`minute()`](hkunit/minute().md) — Returns a HealthKit unit for measuring time in minutes.
- [`hour()`](hkunit/hour().md) — Returns a HealthKit unit for measuring time in hours.
- [`day()`](hkunit/day().md) — Returns a HealthKit unit for measuring time in days.

### Constructing energy units

- [`joule()`](hkunit/joule().md) — Returns a HealthKit unit for measuring energy in joules.
- [`jouleUnit(with:)`](hkunit/jouleunit(with_)~7a7e33.md) — Returns a HealthKit unit for measuring energy, using joule units with the provided prefix.
- [`kilocalorie()`](hkunit/kilocalorie().md) — Returns a HealthKit unit for measuring energy in kilocalories.
- [`largeCalorie()`](hkunit/largecalorie().md) — Returns a HealthKit unit for measuring energy in large calories (Cal).
- [`smallCalorie()`](hkunit/smallcalorie().md) — Returns a HealthKit unit for measuring energy in small calories (cal).
- [`calorie()`](hkunit/calorie().md) — Returns a HealthKit unit for measuring energy in calories. *(deprecated)*

### Constructing power units

- [`watt()`](hkunit/watt().md) — Returns a HealthKit unit for measuring power in watts.
- [`wattUnit(with:)`](hkunit/wattunit(with_)~720d22.md) — Returns a HealthKit unit for measuring power, using watt units with the provided prefix.

### Constructing temperature units

- [`degreeCelsius()`](hkunit/degreecelsius().md) — Returns a HealthKit unit for measuring temperature in degrees Celsius.
- [`degreeFahrenheit()`](hkunit/degreefahrenheit().md) — Returns a HealthKit unit for measuring temperature in degrees Fahrenheit.
- [`kelvin()`](hkunit/kelvin().md) — Returns a HealthKit unit for measuring temperature in kelvins.

### Constructing hearing sensitivity units

- [`decibelHearingLevel()`](hkunit/decibelhearinglevel().md) — Returns a HealthKit unit for measuring the intensity of a sound.

### Constructing frequency units

- [`hertz()`](hkunit/hertz().md) — Returns a HealthKit unit for measuring frequency in hertz.
- [`hertzUnit(with:)`](hkunit/hertzunit(with_)~2d8b46.md) — Returns a HealthKit unit for measuring frequency in hertz with the provided prefix.

### Constructing vision units

- [`diopter()`](hkunit/diopter().md) — Returns a HealthKit unit for measuring the optical power of a lens using diopter units.
- [`prismDiopter()`](hkunit/prismdiopter().md) — Returns a HealthKit unit for measuring the prismatic deviation of a lens using prism diopter units.

### Constructing angle units

- [`degreeAngle()`](hkunit/degreeangle().md) — Returns a HealthKit unit for measuring angles using degrees.
- [`radianAngle()`](hkunit/radianangle().md) — Returns a HealthKit unit for measuring angles using radians.
- [`radianAngleUnit(with:)`](hkunit/radianangleunit(with_)~183c46.md) — Returns a HealthKit unit for measuring angles, using radian units with the provided prefix.

### Constructing electrical conductance units

- [`siemen()`](hkunit/siemen().md) — Returns a HealthKit unit for measuring electrical conductance in siemens.
- [`siemenUnit(with:)`](hkunit/siemenunit(with_)~10a49d.md) — Returns a HealthKit unit for measuring electrical conductance, using siemen units with the provided prefix.

### Electrical potential difference

- [`volt()`](hkunit/volt().md) — Returns a HealthKit unit for measuring the difference in electrical potential using volts.
- [`voltUnit(with:)`](hkunit/voltunit(with_)~a08590.md) — Returns a HealthKit unit for measuring the electrical potential difference in volts with the provided prefix.

### Constructing pharmacology units

- [`internationalUnit()`](hkunit/internationalunit().md) — Returns a HealthKit unit that measures the amount of a biologically active substance in international units (IU).

### Constructing scalar units

- [`count()`](hkunit/count().md) — Returns a HealthKit unit for measuring counts.
- [`percent()`](hkunit/percent().md) — Returns a HealthKit unit for measuring percentages.

### Performing unit math

- [`unitMultiplied(by:)`](hkunit/unitmultiplied(by_)~a17024.md) — Creates a complex unit by multiplying the receiving unit with another unit.
- [`unitDivided(by:)`](hkunit/unitdivided(by_)~bc50ed.md) — Creates a complex unit by dividing the receiving unit by another unit.
- [`unitRaised(toPower:)`](hkunit/unitraised(topower_)~1d18a9.md) — Creates a complex unit by raising the unit to the given power.
- [`reciprocal()`](hkunit/reciprocal().md) — Returns a complex unit representing the unit’s reciprocal.

### Constants

- [`HKMetricPrefix`](hkmetricprefix.md) — Prefixes that can be added to SI units to change the order of magnitude.

### Initializers

- [`init(coder:)`](hkunit/init(coder_)~4dd5ba.md)
- [`init(fromEnergyFormatterUnit:)`](hkunit/init(fromenergyformatterunit_)~6b4826.md)
- [`init(fromLengthFormatterUnit:)`](hkunit/init(fromlengthformatterunit_)~c19032.md)
- [`init(fromMassFormatterUnit:)`](hkunit/init(frommassformatterunit_)~d872bb.md)
- [`init(fromString:)`](hkunit/init(fromstring_)~f7d037.md)

### Type Methods

- [`appleEffortScore()`](hkunit/appleeffortscore().md)
- [`lux()`](hkunit/lux().md) — Returns a HealthKit unit for measuring illuminance in lux.
- [`luxUnit(with:)`](hkunit/luxunit(with_)~b15354.md) — Returns a HealthKit unit for measuring illuminance, using lux units with the provided prefix.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Units and quantities

- [Defining and converting units and quantities](defining-and-converting-units-and-quantities.md) — Create and convert units and quantities.
- [`HKQuantity`](hkquantity.md) — An object that stores a value for a given unit.
- [`HKMetricPrefix`](hkmetricprefix.md) — Prefixes that can be added to SI units to change the order of magnitude.
