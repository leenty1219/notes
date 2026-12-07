---
title: "init(_:weekNumber:)"
path: /documentation/eventkit/ekrecurrencedayofweek/init(_:weeknumber:)
url: https://developer.apple.com/documentation/eventkit/ekrecurrencedayofweek/init(_:weeknumber:)
kind: init
module: EventKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# init(_:weekNumber:)

*Initializer*

Creates and returns an autoreleased day of the week with a given day and week number.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init(_ dayOfTheWeek: EKWeekday, weekNumber: Int)
```

## Parameters

- `dayOfTheWeek`: The day of the week. Values range from `1` to `7`, with Sunday being `1`.
- `weekNumber`: The week number.

## Return Value

The new day of the week.

## See Also

### Creating a Day of the Week

- [`EKWeekday`](../ekweekday.md) — The day of the week.
- [`init(_:)`](init(__)~00a2b9.md) — Creates and returns a day of the week with a given day.
- [`init(dayOfTheWeek:weekNumber:)`](init(dayoftheweek_weeknumber_)~2bda00.md) — Initializes and returns a day of the week with a given day and week number.
