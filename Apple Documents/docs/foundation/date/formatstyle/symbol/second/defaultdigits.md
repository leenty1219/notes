---
title: "defaultDigits"
path: /documentation/foundation/date/formatstyle/symbol/second/defaultdigits
url: https://developer.apple.com/documentation/foundation/date/formatstyle/symbol/second/defaultdigits
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# defaultDigits

*Type Property*

The custom format style that conveys the minimum number of digits that represents the numeric second.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var defaultDigits: Date.FormatStyle.Symbol.Second { get }
```

## Discussion

This style represents the seconds field like `1` or `18`.

## See Also

### Modifying a Second

- [`twoDigits`](twodigits.md) — The custom format style that conveys a two-digit numeric second, zero-padded if necessary.
