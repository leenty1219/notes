---
title: "padded(_:)"
path: /documentation/foundation/date/formatstyle/symbol/year/padded(_:)
url: https://developer.apple.com/documentation/foundation/date/formatstyle/symbol/year/padded(_:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# padded(_:)

*Type Method*

Returns a custom format style that portrays the year of the calendar system of the provided length, zero-padded if necessary.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static func padded(_ length: Int) -> Date.FormatStyle.Symbol.Year
```

## Parameters

- `length`: The length of the string to display a calendar year.

## Return Value

A custom year format style that portrays the year of the calendar system with the provided length.

## Discussion

Use [`padded(_:)`](padded(__)~cd62e0.md) to display a year using three or more digits, zero-padded if necessary. For example, `002`, `020`, `201`, `2017`.

## See Also

### Modifying a Year

- [`defaultDigits`](defaultdigits.md) — The custom year format style showing the minimum number of digits that represents the numeric year.
- [`twoDigits`](twodigits.md) — The custom format style portraying the two-digit numeric year, zero-padded if necessary.
- [`relatedGregorian(minimumLength:)`](relatedgregorian(minimumlength_)~0e0a6e.md) — Returns a custom format style that portrays the year of a non-Gregorian calendar system in the corresponding Gregorian year.
- [`extended(minimumLength:)`](extended(minimumlength_)~0ba724.md) — Returns a custom format style that portrays the year of the calendar system, encompassing all supra-year fields.
