---
title: "isDaylightSavingTime(for:)"
path: /documentation/foundation/nstimezone/isdaylightsavingtime(for:)
url: https://developer.apple.com/documentation/foundation/nstimezone/isdaylightsavingtime(for:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isDaylightSavingTime(for:)

*Instance Method*

Indicates whether the receiver uses daylight saving time on a given date.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func isDaylightSavingTime(for aDate: Date) -> Bool
```

## Parameters

- `aDate`: The date against which to test the receiver.

## Return Value

[`true`](../../swift/true.md) if the receiver uses daylight saving time at `aDate`, otherwise [`false`](../../swift/false.md).

## See Also

### Working with Daylight Savings

- [`isDaylightSavingTime`](isdaylightsavingtime.md) — A Boolean value that indicates whether the receiver is currently using daylight saving time.
- [`daylightSavingTimeOffset`](daylightsavingtimeoffset.md) — The current daylight saving time offset of the receiver.
- [`daylightSavingTimeOffset(for:)`](daylightsavingtimeoffset(for_)~3c8cc8.md) — Returns the daylight saving time offset for a given date.
- [`nextDaylightSavingTimeTransition`](nextdaylightsavingtimetransition.md) — The date of the next daylight saving time transition for the receiver.
- [`nextDaylightSavingTimeTransition(after:)`](nextdaylightsavingtimetransition(after_)~c55969.md) — Returns the next daylight saving time transition after a given date.
