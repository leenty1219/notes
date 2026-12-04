---
title: "daylightSavingTimeOffset"
path: /documentation/foundation/nstimezone/daylightsavingtimeoffset
url: https://developer.apple.com/documentation/foundation/nstimezone/daylightsavingtimeoffset
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# daylightSavingTimeOffset

*Instance Property*

The current daylight saving time offset of the receiver.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var daylightSavingTimeOffset: TimeInterval { get }
```

## See Also

### Working with Daylight Savings

- [`isDaylightSavingTime`](isdaylightsavingtime.md) — A Boolean value that indicates whether the receiver is currently using daylight saving time.
- [`isDaylightSavingTime(for:)`](isdaylightsavingtime(for_)~60ae91.md) — Indicates whether the receiver uses daylight saving time on a given date.
- [`daylightSavingTimeOffset(for:)`](daylightsavingtimeoffset(for_)~3c8cc8.md) — Returns the daylight saving time offset for a given date.
- [`nextDaylightSavingTimeTransition`](nextdaylightsavingtimetransition.md) — The date of the next daylight saving time transition for the receiver.
- [`nextDaylightSavingTimeTransition(after:)`](nextdaylightsavingtimetransition(after_)~c55969.md) — Returns the next daylight saving time transition after a given date.
