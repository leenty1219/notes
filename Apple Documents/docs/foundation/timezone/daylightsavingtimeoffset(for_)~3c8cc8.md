---
title: "daylightSavingTimeOffset(for:)"
path: /documentation/foundation/timezone/daylightsavingtimeoffset(for:)
url: https://developer.apple.com/documentation/foundation/timezone/daylightsavingtimeoffset(for:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# daylightSavingTimeOffset(for:)

*Instance Method*

Returns the daylight saving time offset for a given date.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func daylightSavingTimeOffset(for date: Date = Date()) -> TimeInterval
```

## Parameters

- `date`: The date to use for the calculation. The default value is the current date.

## See Also

### Working with Daylight Savings

- [`isDaylightSavingTime(for:)`](isdaylightsavingtime(for_)~60ae91.md) — Returns a Boolean value that indicates whether the receiver uses daylight saving time at a given date.
- [`nextDaylightSavingTimeTransition`](nextdaylightsavingtimetransition.md) — The date of the next (after the current instant) daylight saving time transition for the time zone.
- [`nextDaylightSavingTimeTransition(after:)`](nextdaylightsavingtimetransition(after_)~c55969.md) — Returns the next daylight saving time transition after a given date.
