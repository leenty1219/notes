---
title: "numberFormatter"
path: /documentation/foundation/massformatter/numberformatter
url: https://developer.apple.com/documentation/foundation/massformatter/numberformatter
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# numberFormatter

*Instance Property*

The number formatter used to format the numbers in a mass strings.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
@NSCopying var numberFormatter: NumberFormatter! { get set }
```

## Discussion

This property defaults to a number formatter using the [`NumberFormatter.Style.decimal`](../numberformatter/style/decimal.md) style. You can provide a different number formatter to customize the mass string’s appearance.

## See Also

### Formatting Mass Strings

- [`isForPersonMassUse`](isforpersonmassuse.md) — A Boolean value that indicates whether the resulting string represents a person’s mass.
- [`getObjectValue(_:for:errorDescription:)`](getobjectvalue(__for_errordescription_)~e58dd2.md) — This method is not supported for the `NSMassFormatter` class.
- [`string(fromKilograms:)`](string(fromkilograms_)~aebf2b.md) — Returns a mass string for the provided value.
- [`string(fromValue:unit:)`](string(fromvalue_unit_)~095972.md) — Returns a properly formatted mass string for the given value and unit.
- [`unitString(fromKilograms:usedUnit:)`](unitstring(fromkilograms_usedunit_)~b5151a.md) — Returns the unit string for the provided value.
- [`unitString(fromValue:unit:)`](unitstring(fromvalue_unit_)~c9026d.md) — Returns the unit string based on the provided value and unit.
- [`unitStyle`](unitstyle.md) — The unit style used by this formatter.
