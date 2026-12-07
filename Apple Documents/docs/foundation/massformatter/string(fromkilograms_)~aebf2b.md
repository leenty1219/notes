---
title: "string(fromKilograms:)"
path: /documentation/foundation/massformatter/string(fromkilograms:)
url: https://developer.apple.com/documentation/foundation/massformatter/string(fromkilograms:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# string(fromKilograms:)

*Instance Method*

Returns a mass string for the provided value.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func string(fromKilograms numberInKilograms: Double) -> String
```

## Parameters

- `numberInKilograms`: The mass’s value in kilograms.

## Return Value

A string that combines a value and a unit string appropriate for the formatter’s locale.

## Discussion

This method converts the provided mass in kilograms into units appropriate for the formatter’s locale.

## See Also

### Formatting Mass Strings

- [`isForPersonMassUse`](isforpersonmassuse.md) — A Boolean value that indicates whether the resulting string represents a person’s mass.
- [`getObjectValue(_:for:errorDescription:)`](getobjectvalue(__for_errordescription_)~e58dd2.md) — This method is not supported for the `NSMassFormatter` class.
- [`numberFormatter`](numberformatter.md) — The number formatter used to format the numbers in a mass strings.
- [`string(fromValue:unit:)`](string(fromvalue_unit_)~095972.md) — Returns a properly formatted mass string for the given value and unit.
- [`unitString(fromKilograms:usedUnit:)`](unitstring(fromkilograms_usedunit_)~b5151a.md) — Returns the unit string for the provided value.
- [`unitString(fromValue:unit:)`](unitstring(fromvalue_unit_)~c9026d.md) — Returns the unit string based on the provided value and unit.
- [`unitStyle`](unitstyle.md) — The unit style used by this formatter.
