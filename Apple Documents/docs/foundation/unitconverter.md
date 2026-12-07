---
title: "UnitConverter"
path: /documentation/foundation/unitconverter
url: https://developer.apple.com/documentation/foundation/unitconverter
kind: class
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# UnitConverter

*Class*

An abstract class that provides a description of how to convert a unit to and from the base unit of its dimension.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class UnitConverter
```

## Overview

For units that can be converted by a scale factor or linear equation, use the concrete subclass [`UnitConverterLinear`](unitconverterlinear.md).

### Subclassing Notes

[`UnitConverter`](unitconverter.md) is an abstract class that is intended for subclassing. You can implement your own subclass of [`UnitConverter`](unitconverter.md) to convert between units according to any desired mapping function. For example, units may be converted using a logarithmic, exponential, or quantile scale.

#### Methods to Override

All subclasses must fully implement the following methods:

- [`baseUnitValue(fromValue:)`](unitconverter/baseunitvalue(fromvalue_)~f1cdc6.md)
- [`value(fromBaseUnitValue:)`](unitconverter/value(frombaseunitvalue_)~1cfb1c.md)

#### Alternatives to Subclassing

As stated above, most physical units can be converted using a linear equation with [`UnitConverterLinear`](unitconverterlinear.md). You should only create a custom subclass of [`UnitConverter`](unitconverter.md) for units that cannot be converted in this way.

## Topics

### Converting Between Units

- [`baseUnitValue(fromValue:)`](unitconverter/baseunitvalue(fromvalue_)~f1cdc6.md) — For a given unit, returns the specified value of that unit in terms of the base unit of its dimension.
- [`value(fromBaseUnitValue:)`](unitconverter/value(frombaseunitvalue_)~1cfb1c.md) — For a given unit, returns the specified value of the base unit in terms of that unit.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`UnitConverterLinear`](unitconverterlinear.md) — A description of how to convert between units using a linear equation.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Conversion

- [`UnitConverterLinear`](unitconverterlinear.md) — A description of how to convert between units using a linear equation.
