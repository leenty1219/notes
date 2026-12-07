---
title: "nextDaylightSavingTimeTransition"
path: /documentation/foundation/timezone/nextdaylightsavingtimetransition
url: https://developer.apple.com/documentation/foundation/timezone/nextdaylightsavingtimetransition
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# nextDaylightSavingTimeTransition

*Instance Property*

The date of the next (after the current instant) daylight saving time transition for the time zone.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var nextDaylightSavingTimeTransition: Date? { get }
```

## Discussion

Depending on the time zone, the value of this property may represent a change of the time zone’s offset from GMT. The value is `nil` if the time zone does not currently observe daylight saving time.

## See Also

### Working with Daylight Savings

- [`isDaylightSavingTime(for:)`](isdaylightsavingtime(for_)~60ae91.md) — Returns a Boolean value that indicates whether the receiver uses daylight saving time at a given date.
- [`daylightSavingTimeOffset(for:)`](daylightsavingtimeoffset(for_)~3c8cc8.md) — Returns the daylight saving time offset for a given date.
- [`nextDaylightSavingTimeTransition(after:)`](nextdaylightsavingtimetransition(after_)~c55969.md) — Returns the next daylight saving time transition after a given date.
