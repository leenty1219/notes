---
title: "string(fromJoules:)"
path: /documentation/foundation/energyformatter/string(fromjoules:)
url: https://developer.apple.com/documentation/foundation/energyformatter/string(fromjoules:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# string(fromJoules:)

*Instance Method*

Returns an energy string for the provided value.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func string(fromJoules numberInJoules: Double) -> String
```

## Parameters

- `numberInJoules`: The energy value in joules.

## Return Value

A string that combines a value and a unit string appropriate for the formatter’s locale.

## Discussion

This method converts the provided value in joules into units appropriate to the formatter’s locale.

## See Also

### Formatting Energy Strings

- [`isForFoodEnergyUse`](isforfoodenergyuse.md) — A Boolean value that indicates whether the energy value is used to measure food energy.
- [`getObjectValue(_:for:errorDescription:)`](getobjectvalue(__for_errordescription_)~e58dd2.md) — This method is not supported for the `NSEnergyFormatter` class.
- [`numberFormatter`](numberformatter.md) — The number formatter used to format the numbers in energy strings.
- [`string(fromValue:unit:)`](string(fromvalue_unit_)~095972.md) — Returns a properly formatted energy string for the given value and unit.
- [`unitString(fromJoules:usedUnit:)`](unitstring(fromjoules_usedunit_)~04bdf3.md) — Returns the unit string for the provided value.
- [`unitString(fromValue:unit:)`](unitstring(fromvalue_unit_)~c9026d.md) — Returns the unit string based on the provided value and unit.
- [`unitStyle`](unitstyle.md) — The unit style used by this formatter.
