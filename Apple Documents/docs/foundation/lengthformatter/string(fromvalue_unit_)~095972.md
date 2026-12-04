---
title: "string(fromValue:unit:)"
path: /documentation/foundation/lengthformatter/string(fromvalue:unit:)
url: https://developer.apple.com/documentation/foundation/lengthformatter/string(fromvalue:unit:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# string(fromValue:unit:)

*Instance Method*

Returns a properly formatted length string for the given value and unit.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func string(fromValue value: Double, unit: LengthFormatter.Unit) -> String
```

## Parameters

- `value`: The length’s value in the given unit.
- `unit`: The unit used in the resulting length string.

## Return Value

A localized string that combines the provided value and unit.

## See Also

### Formatting Length Strings

- [`isForPersonHeightUse`](isforpersonheightuse.md) — A Boolean value that indicates whether the resulting string represents a person’s height.
- [`getObjectValue(_:for:errorDescription:)`](getobjectvalue(__for_errordescription_)~e58dd2.md) — This method is not supported for the `NSLengthFormatter` class.
- [`numberFormatter`](numberformatter.md) — The number formatter used to format the numbers in length strings.
- [`string(fromMeters:)`](string(frommeters_)~69368c.md) — Returns a length string for the provided value.
- [`unitString(fromMeters:usedUnit:)`](unitstring(frommeters_usedunit_)~2d0392.md) — Returns the unit string for the provided value.
- [`unitString(fromValue:unit:)`](unitstring(fromvalue_unit_)~c9026d.md) — Returns the unit string based on the provided value and unit.
- [`unitStyle`](unitstyle.md) — The unit style used by this formatter.
