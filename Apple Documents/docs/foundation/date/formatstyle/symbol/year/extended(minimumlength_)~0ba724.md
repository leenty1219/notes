---
title: "extended(minimumLength:)"
path: /documentation/foundation/date/formatstyle/symbol/year/extended(minimumlength:)
url: https://developer.apple.com/documentation/foundation/date/formatstyle/symbol/year/extended(minimumlength:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# extended(minimumLength:)

*Type Method*

Returns a custom format style that portrays the year of the calendar system, encompassing all supra-year fields.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static func extended(minimumLength: Int = 1) -> Date.FormatStyle.Symbol.Year
```

## Parameters

- `minimumLength`: The minimum length to display the full year.

## Return Value

A custom year format style that portrays the year of the calendar system with the provided minimum length.

## Discussion

The default length is the minimum needed to show the full year.

## See Also

### Modifying a Year

- [`defaultDigits`](defaultdigits.md) — The custom year format style showing the minimum number of digits that represents the numeric year.
- [`twoDigits`](twodigits.md) — The custom format style portraying the two-digit numeric year, zero-padded if necessary.
- [`padded(_:)`](padded(__)~cd62e0.md) — Returns a custom format style that portrays the year of the calendar system of the provided length, zero-padded if necessary.
- [`relatedGregorian(minimumLength:)`](relatedgregorian(minimumlength_)~0e0a6e.md) — Returns a custom format style that portrays the year of a non-Gregorian calendar system in the corresponding Gregorian year.
