---
title: "defaultDigits"
path: /documentation/foundation/date/formatstyle/symbol/minute/defaultdigits
url: https://developer.apple.com/documentation/foundation/date/formatstyle/symbol/minute/defaultdigits
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# defaultDigits

*Type Property*

The custom minute format style showing the minimum number of digits that represents the numeric minute.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var defaultDigits: Date.FormatStyle.Symbol.Minute { get }
```

## Discussion

For example, this style represents one minute past the hour as `1`, and eighteen past as `18`.

## See Also

### Modifying a Minute

- [`twoDigits`](twodigits.md) — The custom format style that shows the two-digit numeric minute, zero-padded if necessary.
