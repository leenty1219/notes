---
title: "HKQuantity"
path: /documentation/healthkit/hkquantity
url: https://developer.apple.com/documentation/healthkit/hkquantity
kind: class
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKQuantity

*Class*

An object that stores a value for a given unit.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
class HKQuantity
```

## Mentioned in

- [Defining and converting units and quantities](defining-and-converting-units-and-quantities.md)
- [Saving data to HealthKit](saving-data-to-healthkit.md)

## Overview

HealthKit uses quantity objects to store numerical data. When you create a quantity, you provide both the quantity’s value and unit.

Quantities are immutable objects: Their values are set when the object is first created and cannot change.

### Converting Units

You can request the value from a quantity object in any compatible units. For example,  if you create a length quantity in feet, you can then request the length in meters. The quantity object automatically converts its value to the requested units.

### Using Quantities

As with many HealthKit classes, don’t subclass the [`HKQuantity`](hkquantity.md) class. To help promote sharing data between apps, [`HKQuantity`](hkquantity.md) objects use only the units defined by the [`HKUnit`](hkunit.md) class.

## Topics

### Creating Quantities

- [`init(unit:doubleValue:)`](hkquantity/init(unit_doublevalue_)~33a353.md) — Instantiates and returns a new quantity object.

### Working With Units

- [`is(compatibleWith:)`](hkquantity/is(compatiblewith_)~26b570.md) — Returns a boolean value indicating whether the quantity is compatible with the provided unit.
- [`doubleValue(for:)`](hkquantity/doublevalue(for_)~729213.md) — Returns the quantity’s value in the provided unit.

### Comparing Quantities

- [`compare(_:)`](hkquantity/compare(__)~fdc881.md) — Compares two values after converting them to the same units.

### Initializers

- [`init(coder:)`](hkquantity/init(coder_)~4dd5ba.md)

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
- [`HKUnit`](hkunit.md) — A class for managing the units of measure within HealthKit.
- [`HKMetricPrefix`](hkmetricprefix.md) — Prefixes that can be added to SI units to change the order of magnitude.
