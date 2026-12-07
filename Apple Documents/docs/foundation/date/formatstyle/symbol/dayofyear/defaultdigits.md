---
title: "defaultDigits"
path: /documentation/foundation/date/formatstyle/symbol/dayofyear/defaultdigits
url: https://developer.apple.com/documentation/foundation/date/formatstyle/symbol/dayofyear/defaultdigits
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# defaultDigits

*Type Property*

Custom format style portraying the minimum number of digits that represents the numeric day of the year.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var defaultDigits: Date.FormatStyle.Symbol.DayOfYear { get }
```

## Discussion

For example, `1`, `18`, `317`.

## See Also

### Modifying a Day of Year Value

- [`threeDigits`](threedigits.md) — Custom format style portraying the three-digit numeric day of the year, zero-padded if necessary.
- [`twoDigits`](twodigits.md) — Custom format style portraying the two-digit numeric day of the year, zero-padded if necessary.
