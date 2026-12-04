---
title: "unitStyle"
path: /documentation/foundation/massformatter/unitstyle
url: https://developer.apple.com/documentation/foundation/massformatter/unitstyle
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

### Formatting Mass Strings

- [`isForPersonMassUse`](isforpersonmassuse.md) — A Boolean value that indicates whether the resulting string represents a person’s mass.
- [`getObjectValue(_:for:errorDescription:)`](getobjectvalue(__for_errordescription_)~e58dd2.md) — This method is not supported for the `NSMassFormatter` class.
- [`numberFormatter`](numberformatter.md) — The number formatter used to format the numbers in a mass strings.
- [`string(fromKilograms:)`](string(fromkilograms_)~aebf2b.md) — Returns a mass string for the provided value.
- [`string(fromValue:unit:)`](string(fromvalue_unit_)~095972.md) — Returns a properly formatted mass string for the given value and unit.
- [`unitString(fromKilograms:usedUnit:)`](unitstring(fromkilograms_usedunit_)~b5151a.md) — Returns the unit string for the provided value.
- [`unitString(fromValue:unit:)`](unitstring(fromvalue_unit_)~c9026d.md) — Returns the unit string based on the provided value and unit.
