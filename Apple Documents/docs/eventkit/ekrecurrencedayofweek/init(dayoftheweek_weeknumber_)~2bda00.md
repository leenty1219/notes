---
title: "init(dayOfTheWeek:weekNumber:)"
path: /documentation/eventkit/ekrecurrencedayofweek/init(dayoftheweek:weeknumber:)
url: https://developer.apple.com/documentation/eventkit/ekrecurrencedayofweek/init(dayoftheweek:weeknumber:)
kind: init
module: EventKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# init(dayOfTheWeek:weekNumber:)

*Initializer*

Initializes and returns a day of the week with a given day and week number.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
init(dayOfTheWeek: EKWeekday, weekNumber: Int)
```

## Parameters

- `dayOfTheWeek`: The day of the week. Values range from `1` to `7`, with Sunday being `1`.
- `weekNumber`: The week number.

## Return Value

The initialized day of the week.

## See Also

### Creating a Day of the Week

- [`EKWeekday`](../ekweekday.md) — The day of the week.
- [`init(_:)`](init(__)~00a2b9.md) — Creates and returns a day of the week with a given day.
- [`init(_:weekNumber:)`](init(__weeknumber_)~7bc121.md) — Creates and returns an autoreleased day of the week with a given day and week number.
