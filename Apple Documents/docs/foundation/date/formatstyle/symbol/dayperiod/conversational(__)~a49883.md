---
title: "conversational(_:)"
path: /documentation/foundation/date/formatstyle/symbol/dayperiod/conversational(_:)
url: https://developer.apple.com/documentation/foundation/date/formatstyle/symbol/dayperiod/conversational(_:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# conversational(_:)

*Type Method*

Static factory method that creates a custom day period format style using a conversational style.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static func conversational(_ width: Date.FormatStyle.Symbol.DayPeriod.Width) -> Date.FormatStyle.Symbol.DayPeriod
```

## Parameters

- `width`: Specifies the width of the string result.

## Return Value

A day period format style appropriate for the locale and specified width.

## See Also

### Modifying a Day Period

- [`standard(_:)`](standard(__)~3596b2.md) — Static factory method that creates a custom day period format style using a standard style.
- [`with12s(_:)`](with12s(__)~c2736a.md) — Static factory method that creates a custom day period format style using a style that represents midday and midnight.
