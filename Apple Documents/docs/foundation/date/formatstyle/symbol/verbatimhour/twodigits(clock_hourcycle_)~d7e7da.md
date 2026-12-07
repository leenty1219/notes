---
title: "twoDigits(clock:hourCycle:)"
path: /documentation/foundation/date/formatstyle/symbol/verbatimhour/twodigits(clock:hourcycle:)
url: https://developer.apple.com/documentation/foundation/date/formatstyle/symbol/verbatimhour/twodigits(clock:hourcycle:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# twoDigits(clock:hourCycle:)

*Type Method*

Creates a custom format style portraying two digits that represent the hour.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static func twoDigits(clock: Date.FormatStyle.Symbol.VerbatimHour.Clock, hourCycle: Date.FormatStyle.Symbol.VerbatimHour.HourCycle) -> Date.FormatStyle.Symbol.VerbatimHour
```

## Parameters

- `clock`: The clock representation.
- `hourCycle`: The start of the clock representation.

## Return Value

An hour format style customized according to the specified clock representation and the start of the clock representation.

## See Also

### Modifying a Verbatim Hour

- [`defaultDigits(clock:hourCycle:)`](defaultdigits(clock_hourcycle_)~244bc7.md) — Creates a custom format style portraying the minimum number of digits that represents the hour.
