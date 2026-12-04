---
title: "isDaylightSavingTime"
path: /documentation/foundation/nstimezone/isdaylightsavingtime
url: https://developer.apple.com/documentation/foundation/nstimezone/isdaylightsavingtime
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isDaylightSavingTime

*Instance Property*

A Boolean value that indicates whether the receiver is currently using daylight saving time.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var isDaylightSavingTime: Bool { get }
```

## Discussion

If [`true`](../../swift/true.md), the receiver is currently using daylight saving time, otherwise [`false`](../../swift/false.md). This property invokes [`isDaylightSavingTime(for:)`](isdaylightsavingtime(for_)~60ae91.md) with the current date as the argument.

## See Also

### Working with Daylight Savings

- [`isDaylightSavingTime(for:)`](isdaylightsavingtime(for_)~60ae91.md) — Indicates whether the receiver uses daylight saving time on a given date.
- [`daylightSavingTimeOffset`](daylightsavingtimeoffset.md) — The current daylight saving time offset of the receiver.
- [`daylightSavingTimeOffset(for:)`](daylightsavingtimeoffset(for_)~3c8cc8.md) — Returns the daylight saving time offset for a given date.
- [`nextDaylightSavingTimeTransition`](nextdaylightsavingtimetransition.md) — The date of the next daylight saving time transition for the receiver.
- [`nextDaylightSavingTimeTransition(after:)`](nextdaylightsavingtimetransition(after_)~c55969.md) — Returns the next daylight saving time transition after a given date.
