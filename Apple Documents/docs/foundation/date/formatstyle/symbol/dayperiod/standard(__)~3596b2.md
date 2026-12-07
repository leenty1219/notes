---
title: "standard(_:)"
path: /documentation/foundation/date/formatstyle/symbol/dayperiod/standard(_:)
url: https://developer.apple.com/documentation/foundation/date/formatstyle/symbol/dayperiod/standard(_:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# standard(_:)

*Type Method*

Static factory method that creates a custom day period format style using a standard style.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static func standard(_ width: Date.FormatStyle.Symbol.DayPeriod.Width) -> Date.FormatStyle.Symbol.DayPeriod
```

## Parameters

- `width`: Specifies the width of the string result.

## Return Value

A day period format style appropriate for the locale and specified width.

## See Also

### Modifying a Day Period

- [`conversational(_:)`](conversational(__)~a49883.md) — Static factory method that creates a custom day period format style using a conversational style.
- [`with12s(_:)`](with12s(__)~c2736a.md) — Static factory method that creates a custom day period format style using a style that represents midday and midnight.
