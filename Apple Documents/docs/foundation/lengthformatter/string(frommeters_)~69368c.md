---
title: "string(fromMeters:)"
path: /documentation/foundation/lengthformatter/string(frommeters:)
url: https://developer.apple.com/documentation/foundation/lengthformatter/string(frommeters:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# string(fromMeters:)

*Instance Method*

Returns a length string for the provided value.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func string(fromMeters numberInMeters: Double) -> String
```

## Parameters

- `numberInMeters`: The length’s value in meters.

## Return Value

A string that combines a value and a unit string appropriate for the formatter’s locale.

## Discussion

This method converts the provided length into units appropriate for the formatter’s locale.

## See Also

### Formatting Length Strings

- [`isForPersonHeightUse`](isforpersonheightuse.md) — A Boolean value that indicates whether the resulting string represents a person’s height.
- [`getObjectValue(_:for:errorDescription:)`](getobjectvalue(__for_errordescription_)~e58dd2.md) — This method is not supported for the `NSLengthFormatter` class.
- [`numberFormatter`](numberformatter.md) — The number formatter used to format the numbers in length strings.
- [`string(fromValue:unit:)`](string(fromvalue_unit_)~095972.md) — Returns a properly formatted length string for the given value and unit.
- [`unitString(fromMeters:usedUnit:)`](unitstring(frommeters_usedunit_)~2d0392.md) — Returns the unit string for the provided value.
- [`unitString(fromValue:unit:)`](unitstring(fromvalue_unit_)~c9026d.md) — Returns the unit string based on the provided value and unit.
- [`unitStyle`](unitstyle.md) — The unit style used by this formatter.
