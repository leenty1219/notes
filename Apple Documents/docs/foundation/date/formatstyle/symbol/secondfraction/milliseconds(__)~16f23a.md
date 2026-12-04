---
title: "milliseconds(_:)"
path: /documentation/foundation/date/formatstyle/symbol/secondfraction/milliseconds(_:)
url: https://developer.apple.com/documentation/foundation/date/formatstyle/symbol/secondfraction/milliseconds(_:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# milliseconds(_:)

*Type Method*

Creates a custom format style representing the milliseconds elapsed in a day.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static func milliseconds(_ val: Int) -> Date.FormatStyle.Symbol.SecondFraction
```

## Parameters

- `val`: Length of the string representation of the number of milliseconds elapsed in a day.

## Return Value

Returns the number of milliseconds elapsed in the day.

## See Also

### Modifying a Second Fraction

- [`fractional(_:)`](fractional(__)~0abeb9.md) — Creates a custom format style representing the fractional seconds component of a date.
