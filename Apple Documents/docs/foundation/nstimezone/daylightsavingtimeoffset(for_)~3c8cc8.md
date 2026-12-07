---
title: "daylightSavingTimeOffset(for:)"
path: /documentation/foundation/nstimezone/daylightsavingtimeoffset(for:)
url: https://developer.apple.com/documentation/foundation/nstimezone/daylightsavingtimeoffset(for:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# daylightSavingTimeOffset(for:)

*Instance Method*

Returns the daylight saving time offset for a given date.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func daylightSavingTimeOffset(for aDate: Date) -> TimeInterval
```

## Parameters

- `aDate`: A date.

## Return Value

The daylight saving time offset for `aDate`.

## See Also

### Working with Daylight Savings

- [`isDaylightSavingTime`](isdaylightsavingtime.md) — A Boolean value that indicates whether the receiver is currently using daylight saving time.
- [`isDaylightSavingTime(for:)`](isdaylightsavingtime(for_)~60ae91.md) — Indicates whether the receiver uses daylight saving time on a given date.
- [`daylightSavingTimeOffset`](daylightsavingtimeoffset.md) — The current daylight saving time offset of the receiver.
- [`nextDaylightSavingTimeTransition`](nextdaylightsavingtimetransition.md) — The date of the next daylight saving time transition for the receiver.
- [`nextDaylightSavingTimeTransition(after:)`](nextdaylightsavingtimetransition(after_)~c55969.md) — Returns the next daylight saving time transition after a given date.
