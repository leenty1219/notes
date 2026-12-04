---
title: "unitString(fromJoules:usedUnit:)"
path: /documentation/foundation/energyformatter/unitstring(fromjoules:usedunit:)
url: https://developer.apple.com/documentation/foundation/energyformatter/unitstring(fromjoules:usedunit:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# unitString(fromJoules:usedUnit:)

*Instance Method*

Returns the unit string for the provided value.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func unitString(fromJoules numberInJoules: Double, usedUnit unitp: UnsafeMutablePointer<EnergyFormatter.Unit>?) -> String
```

## Parameters

- `numberInJoules`: The energy value in joules.
- `unitp`: An output parameter. This will hold the [`EnergyFormatter.Unit`](unit.md) value that corresponds to the returned units.

## Return Value

A localized string representing the unit.

## Discussion

This method selects the correct unit based on the formatter’s locale, the magnitude of the value, and the [`isForFoodEnergyUse`](isforfoodenergyuse.md) property.

## See Also

### Formatting Energy Strings

- [`isForFoodEnergyUse`](isforfoodenergyuse.md) — A Boolean value that indicates whether the energy value is used to measure food energy.
- [`getObjectValue(_:for:errorDescription:)`](getobjectvalue(__for_errordescription_)~e58dd2.md) — This method is not supported for the `NSEnergyFormatter` class.
- [`numberFormatter`](numberformatter.md) — The number formatter used to format the numbers in energy strings.
- [`string(fromJoules:)`](string(fromjoules_)~62d74c.md) — Returns an energy string for the provided value.
- [`string(fromValue:unit:)`](string(fromvalue_unit_)~095972.md) — Returns a properly formatted energy string for the given value and unit.
- [`unitString(fromValue:unit:)`](unitstring(fromvalue_unit_)~c9026d.md) — Returns the unit string based on the provided value and unit.
- [`unitStyle`](unitstyle.md) — The unit style used by this formatter.
