---
title: "unitStyle"
path: /documentation/foundation/lengthformatter/unitstyle
url: https://developer.apple.com/documentation/foundation/lengthformatter/unitstyle
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# unitStyle

*Instance Property*

The unit style used by this formatter.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var unitStyle: Formatter.UnitStyle { get set }
```

## Discussion

This property defaults to [`Formatter.UnitStyle.medium`](../formatter/unitstyle/medium.md). For a complete list of unit styles, see [`Formatter.UnitStyle`](../formatter/unitstyle.md).

## See Also

### Formatting Length Strings

- [`isForPersonHeightUse`](isforpersonheightuse.md) — A Boolean value that indicates whether the resulting string represents a person’s height.
- [`getObjectValue(_:for:errorDescription:)`](getobjectvalue(__for_errordescription_)~e58dd2.md) — This method is not supported for the `NSLengthFormatter` class.
- [`numberFormatter`](numberformatter.md) — The number formatter used to format the numbers in length strings.
- [`string(fromMeters:)`](string(frommeters_)~69368c.md) — Returns a length string for the provided value.
- [`string(fromValue:unit:)`](string(fromvalue_unit_)~095972.md) — Returns a properly formatted length string for the given value and unit.
- [`unitString(fromMeters:usedUnit:)`](unitstring(frommeters_usedunit_)~2d0392.md) — Returns the unit string for the provided value.
- [`unitString(fromValue:unit:)`](unitstring(fromvalue_unit_)~c9026d.md) — Returns the unit string based on the provided value and unit.
