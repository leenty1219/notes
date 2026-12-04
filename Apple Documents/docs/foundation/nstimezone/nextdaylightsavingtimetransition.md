---
title: "nextDaylightSavingTimeTransition"
path: /documentation/foundation/nstimezone/nextdaylightsavingtimetransition
url: https://developer.apple.com/documentation/foundation/nstimezone/nextdaylightsavingtimetransition
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# nextDaylightSavingTimeTransition

*Instance Property*

The date of the next daylight saving time transition for the receiver.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var nextDaylightSavingTimeTransition: Date? { get }
```

## Discussion

This property contains the date of the next (after the current instant) daylight saving time transition for the receiver. Depending on the time zone of the receiver, the value of this property may represent a change of the time zone’s offset from GMT. Returns `nil` if the time zone of the receiver does not currently observe daylight saving time.

## See Also

### Working with Daylight Savings

- [`isDaylightSavingTime`](isdaylightsavingtime.md) — A Boolean value that indicates whether the receiver is currently using daylight saving time.
- [`isDaylightSavingTime(for:)`](isdaylightsavingtime(for_)~60ae91.md) — Indicates whether the receiver uses daylight saving time on a given date.
- [`daylightSavingTimeOffset`](daylightsavingtimeoffset.md) — The current daylight saving time offset of the receiver.
- [`daylightSavingTimeOffset(for:)`](daylightsavingtimeoffset(for_)~3c8cc8.md) — Returns the daylight saving time offset for a given date.
- [`nextDaylightSavingTimeTransition(after:)`](nextdaylightsavingtimetransition(after_)~c55969.md) — Returns the next daylight saving time transition after a given date.
