---
title: "twoDigits"
path: /documentation/foundation/date/formatstyle/symbol/month/twodigits
url: https://developer.apple.com/documentation/foundation/date/formatstyle/symbol/month/twodigits
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# twoDigits

*Type Property*

The custom month format style that uses two digits to represent the numeric month.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var twoDigits: Date.FormatStyle.Symbol.Month { get }
```

## Discussion

This style represents the month like `01` or `12`.

## See Also

### Modifying a Month

- [`abbreviated`](abbreviated.md) — The abbreviated representation of a month.
- [`defaultDigits`](defaultdigits.md) — Custom month format style showing the minimum number of digits that represents the numeric month.
- [`narrow`](narrow.md) — The shortest representation of a month.
- [`wide`](wide.md) — The full representation of a month.
