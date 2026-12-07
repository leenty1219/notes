---
title: "unitString(fromMeters:usedUnit:)"
path: /documentation/foundation/lengthformatter/unitstring(frommeters:usedunit:)
url: https://developer.apple.com/documentation/foundation/lengthformatter/unitstring(frommeters:usedunit:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# unitString(fromMeters:usedUnit:)

*Instance Method*

Returns the unit string for the provided value.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func unitString(fromMeters numberInMeters: Double, usedUnit unitp: UnsafeMutablePointer<LengthFormatter.Unit>?) -> String
```

## Parameters

- `numberInMeters`: The length’s value in meters.
- `unitp`: An output parameter. This will hold the [`LengthFormatter.Unit`](unit.md) value that corresponds to the returned units.

## Return Value

A localized string representing the unit.

## Discussion

This method selects the correct unit based on the formatter’s locale, the magnitude of the value, and the [`isForPersonHeightUse`](isforpersonheightuse.md) property.

## See Also

### Formatting Length Strings

- [`isForPersonHeightUse`](isforpersonheightuse.md) — A Boolean value that indicates whether the resulting string represents a person’s height.
- [`getObjectValue(_:for:errorDescription:)`](getobjectvalue(__for_errordescription_)~e58dd2.md) — This method is not supported for the `NSLengthFormatter` class.
- [`numberFormatter`](numberformatter.md) — The number formatter used to format the numbers in length strings.
- [`string(fromMeters:)`](string(frommeters_)~69368c.md) — Returns a length string for the provided value.
- [`string(fromValue:unit:)`](string(fromvalue_unit_)~095972.md) — Returns a properly formatted length string for the given value and unit.
- [`unitString(fromValue:unit:)`](unitstring(fromvalue_unit_)~c9026d.md) — Returns the unit string based on the provided value and unit.
- [`unitStyle`](unitstyle.md) — The unit style used by this formatter.
