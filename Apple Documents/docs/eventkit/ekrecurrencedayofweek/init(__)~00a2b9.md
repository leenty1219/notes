---
title: "init(_:)"
path: /documentation/eventkit/ekrecurrencedayofweek/init(_:)
url: https://developer.apple.com/documentation/eventkit/ekrecurrencedayofweek/init(_:)
kind: init
module: EventKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# init(_:)

*Initializer*

Creates and returns a day of the week with a given day.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init(_ dayOfTheWeek: EKWeekday)
```

## Parameters

- `dayOfTheWeek`: The day of the week. Values range from `1` to `7`, with Sunday being `1`.

## Return Value

The new day of the week.

## Discussion

The week number of the returned day of the week is `0`.

## See Also

### Creating a Day of the Week

- [`EKWeekday`](../ekweekday.md) — The day of the week.
- [`init(_:weekNumber:)`](init(__weeknumber_)~7bc121.md) — Creates and returns an autoreleased day of the week with a given day and week number.
- [`init(dayOfTheWeek:weekNumber:)`](init(dayoftheweek_weeknumber_)~2bda00.md) — Initializes and returns a day of the week with a given day and week number.
