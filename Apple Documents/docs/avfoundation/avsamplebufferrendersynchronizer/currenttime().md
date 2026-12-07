---
title: "currentTime()"
path: /documentation/avfoundation/avsamplebufferrendersynchronizer/currenttime()
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferrendersynchronizer/currenttime()
kind: method
module: AVFoundation
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# currentTime()

*Instance Method*

Returns the current time of the synchronizer.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
func currentTime() -> CMTime
```

## Return Value

A [`CMTime`](../../coremedia/cmtime.md) object.

## See Also

### Accessing time information

- [`timebase`](timebase.md) — The synchronizer’s rendering timebase which determines how it interprets timestamps.
- [`rate`](rate.md) — The current playback rate.
- [`setRate(_:time:)`](setrate(__time_)~f294af.md) — Sets the renderer’s time and rate.
- [`setRate(_:time:atHostTime:)`](setrate(__time_athosttime_)~012339.md) — Sets the playback rate and the relationship between the current time and host time.
- [`rateDidChangeNotification`](ratedidchangenotification.md) — The synchronizer’s rendering rate changed.
- [`delaysRateChangeUntilHasSufficientMediaData`](delaysratechangeuntilhassufficientmediadata.md) — A Boolean value that Indicates whether the playback should start immediately on rate change requests.
