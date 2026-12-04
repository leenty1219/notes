---
title: "with12s(_:)"
path: /documentation/foundation/date/formatstyle/symbol/dayperiod/with12s(_:)
url: https://developer.apple.com/documentation/foundation/date/formatstyle/symbol/dayperiod/with12s(_:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# with12s(_:)

*Type Method*

Static factory method that creates a custom day period format style using a style that represents midday and midnight.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static func with12s(_ width: Date.FormatStyle.Symbol.DayPeriod.Width) -> Date.FormatStyle.Symbol.DayPeriod
```

## Parameters

- `width`: Specifies the width of the string result.

## Return Value

A day period format style appropriate for the locale and specified width.

## See Also

### Modifying a Day Period

- [`conversational(_:)`](conversational(__)~a49883.md) — Static factory method that creates a custom day period format style using a conversational style.
- [`standard(_:)`](standard(__)~3596b2.md) — Static factory method that creates a custom day period format style using a standard style.
