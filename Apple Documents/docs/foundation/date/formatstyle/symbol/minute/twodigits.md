---
title: "twoDigits"
path: /documentation/foundation/date/formatstyle/symbol/minute/twodigits
url: https://developer.apple.com/documentation/foundation/date/formatstyle/symbol/minute/twodigits
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# twoDigits

*Type Property*

The custom format style that shows the two-digit numeric minute, zero-padded if necessary.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var twoDigits: Date.FormatStyle.Symbol.Minute { get }
```

## Discussion

For example, this style represents one minute past the hour as `01`, and eighteen past as `18`.

## See Also

### Modifying a Minute

- [`defaultDigits`](defaultdigits.md) — The custom minute format style showing the minimum number of digits that represents the numeric minute.
