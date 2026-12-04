---
title: "isForFoodEnergyUse"
path: /documentation/foundation/energyformatter/isforfoodenergyuse
url: https://developer.apple.com/documentation/foundation/energyformatter/isforfoodenergyuse
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isForFoodEnergyUse

*Instance Property*

A Boolean value that indicates whether the energy value is used to measure food energy.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var isForFoodEnergyUse: Bool { get set }
```

## Discussion

Returns [`true`](../../swift/true.md) if the energy is used to measure food energy; otherwise, [`false`](../../swift/false.md). If set to [`true`](../../swift/true.md), [`EnergyFormatter.Unit.kilocalorie`](unit/kilocalorie.md) may be represented using “C” instead of “kcal”. By default, this property returns [`false`](../../swift/false.md).

## See Also

### Formatting Energy Strings

- [`getObjectValue(_:for:errorDescription:)`](getobjectvalue(__for_errordescription_)~e58dd2.md) — This method is not supported for the `NSEnergyFormatter` class.
- [`numberFormatter`](numberformatter.md) — The number formatter used to format the numbers in energy strings.
- [`string(fromJoules:)`](string(fromjoules_)~62d74c.md) — Returns an energy string for the provided value.
- [`string(fromValue:unit:)`](string(fromvalue_unit_)~095972.md) — Returns a properly formatted energy string for the given value and unit.
- [`unitString(fromJoules:usedUnit:)`](unitstring(fromjoules_usedunit_)~04bdf3.md) — Returns the unit string for the provided value.
- [`unitString(fromValue:unit:)`](unitstring(fromvalue_unit_)~c9026d.md) — Returns the unit string based on the provided value and unit.
- [`unitStyle`](unitstyle.md) — The unit style used by this formatter.
