---
title: "string(fromValue:unit:)"
path: /documentation/foundation/energyformatter/string(fromvalue:unit:)
url: https://developer.apple.com/documentation/foundation/energyformatter/string(fromvalue:unit:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# string(fromValue:unit:)

*Instance Method*

Returns a properly formatted energy string for the given value and unit.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func string(fromValue value: Double, unit: EnergyFormatter.Unit) -> String
```

## Parameters

- `value`: The energy value in the given unit.
- `unit`: The unit used in the resulting energy string.

## Return Value

A localized string that combines the provided value and unit.

## See Also

### Formatting Energy Strings

- [`isForFoodEnergyUse`](isforfoodenergyuse.md) — A Boolean value that indicates whether the energy value is used to measure food energy.
- [`getObjectValue(_:for:errorDescription:)`](getobjectvalue(__for_errordescription_)~e58dd2.md) — This method is not supported for the `NSEnergyFormatter` class.
- [`numberFormatter`](numberformatter.md) — The number formatter used to format the numbers in energy strings.
- [`string(fromJoules:)`](string(fromjoules_)~62d74c.md) — Returns an energy string for the provided value.
- [`unitString(fromJoules:usedUnit:)`](unitstring(fromjoules_usedunit_)~04bdf3.md) — Returns the unit string for the provided value.
- [`unitString(fromValue:unit:)`](unitstring(fromvalue_unit_)~c9026d.md) — Returns the unit string based on the provided value and unit.
- [`unitStyle`](unitstyle.md) — The unit style used by this formatter.
