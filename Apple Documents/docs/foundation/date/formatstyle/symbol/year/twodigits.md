---
title: "twoDigits"
path: /documentation/foundation/date/formatstyle/symbol/year/twodigits
url: https://developer.apple.com/documentation/foundation/date/formatstyle/symbol/year/twodigits
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# twoDigits

*Type Property*

The custom format style portraying the two-digit numeric year, zero-padded if necessary.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var twoDigits: Date.FormatStyle.Symbol.Year { get }
```

## See Also

### Modifying a Year

- [`defaultDigits`](defaultdigits.md) — The custom year format style showing the minimum number of digits that represents the numeric year.
- [`padded(_:)`](padded(__)~cd62e0.md) — Returns a custom format style that portrays the year of the calendar system of the provided length, zero-padded if necessary.
- [`relatedGregorian(minimumLength:)`](relatedgregorian(minimumlength_)~0e0a6e.md) — Returns a custom format style that portrays the year of a non-Gregorian calendar system in the corresponding Gregorian year.
- [`extended(minimumLength:)`](extended(minimumlength_)~0ba724.md) — Returns a custom format style that portrays the year of the calendar system, encompassing all supra-year fields.
