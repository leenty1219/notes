---
title: "isForPersonMassUse"
path: /documentation/foundation/massformatter/isforpersonmassuse
url: https://developer.apple.com/documentation/foundation/massformatter/isforpersonmassuse
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isForPersonMassUse

*Instance Property*

A Boolean value that indicates whether the resulting string represents a person’s mass.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var isForPersonMassUse: Bool { get set }
```

## Discussion

Returns [`true`](../../swift/true.md) if the value passed to [`string(fromKilograms:)`](string(fromkilograms_)~aebf2b.md) or [`unitString(fromKilograms:usedUnit:)`](unitstring(fromkilograms_usedunit_)~b5151a.md) is a person’s mass; otherwise, [`false`](../../swift/false.md). By default, this property returns [`false`](../../swift/false.md).

The mass formatter uses this property when determining the best unit for a given locale (for example, in the [`string(fromKilograms:)`](string(fromkilograms_)~aebf2b.md) method).

## See Also

### Formatting Mass Strings

- [`getObjectValue(_:for:errorDescription:)`](getobjectvalue(__for_errordescription_)~e58dd2.md) — This method is not supported for the `NSMassFormatter` class.
- [`numberFormatter`](numberformatter.md) — The number formatter used to format the numbers in a mass strings.
- [`string(fromKilograms:)`](string(fromkilograms_)~aebf2b.md) — Returns a mass string for the provided value.
- [`string(fromValue:unit:)`](string(fromvalue_unit_)~095972.md) — Returns a properly formatted mass string for the given value and unit.
- [`unitString(fromKilograms:usedUnit:)`](unitstring(fromkilograms_usedunit_)~b5151a.md) — Returns the unit string for the provided value.
- [`unitString(fromValue:unit:)`](unitstring(fromvalue_unit_)~c9026d.md) — Returns the unit string based on the provided value and unit.
- [`unitStyle`](unitstyle.md) — The unit style used by this formatter.
