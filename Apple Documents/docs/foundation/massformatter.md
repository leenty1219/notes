---
title: "MassFormatter"
path: /documentation/foundation/massformatter
url: https://developer.apple.com/documentation/foundation/massformatter
kind: class
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# MassFormatter

*Class*

A formatter that provides localized descriptions of mass and weight values.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class MassFormatter
```

## Overview

> **Note**
>
>  As of iOS 10, macOS 10.12, tvOS 10, and watchOS 3, Foundation provides the [`MeasurementFormatter`](measurementformatter.md) class, which can be used to represent quantities of [`UnitMass`](unitmass.md) to provide equivalent functionality to [`MassFormatter`](massformatter.md). You are encouraged to transition to these new Foundation Units and Measurements APIs whenever possible.

## Topics

### Formatting Mass Strings

- [`isForPersonMassUse`](massformatter/isforpersonmassuse.md) — A Boolean value that indicates whether the resulting string represents a person’s mass.
- [`getObjectValue(_:for:errorDescription:)`](massformatter/getobjectvalue(__for_errordescription_)~e58dd2.md) — This method is not supported for the `NSMassFormatter` class.
- [`numberFormatter`](massformatter/numberformatter.md) — The number formatter used to format the numbers in a mass strings.
- [`string(fromKilograms:)`](massformatter/string(fromkilograms_)~aebf2b.md) — Returns a mass string for the provided value.
- [`string(fromValue:unit:)`](massformatter/string(fromvalue_unit_)~095972.md) — Returns a properly formatted mass string for the given value and unit.
- [`unitString(fromKilograms:usedUnit:)`](massformatter/unitstring(fromkilograms_usedunit_)~b5151a.md) — Returns the unit string for the provided value.
- [`unitString(fromValue:unit:)`](massformatter/unitstring(fromvalue_unit_)~c9026d.md) — Returns the unit string based on the provided value and unit.
- [`unitStyle`](massformatter/unitstyle.md) — The unit style used by this formatter.

### Constants

- [`MassFormatter.Unit`](massformatter/unit.md) — The units supported by the `NSMassFormatter` class.

## Relationships

### Inherits From

- [`Formatter`](formatter.md) — An abstract class that declares an interface for objects that create, interpret, and validate the textual representation of values.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Deprecated

- [`LengthFormatter`](lengthformatter.md) — A formatter that provides localized descriptions of linear distances, such as length and height measurements.
- [`EnergyFormatter`](energyformatter.md) — A formatter that provides localized descriptions of energy values.
