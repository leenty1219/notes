---
title: "rate"
path: /documentation/avfoundation/avsamplebufferrendersynchronizer/rate
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferrendersynchronizer/rate
kind: property
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# rate

*Instance Property*

The current playback rate.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
var rate: Float { get set }
```

## Discussion

A value of `0.0` means playback has stopped. A value of `1.0` tells the renderer to play at the natural rate of the media. This property must be greater than or equal to `0.0`.

## See Also

### Accessing time information

- [`currentTime()`](currenttime().md) — Returns the current time of the synchronizer.
- [`timebase`](timebase.md) — The synchronizer’s rendering timebase which determines how it interprets timestamps.
- [`setRate(_:time:)`](setrate(__time_)~f294af.md) — Sets the renderer’s time and rate.
- [`setRate(_:time:atHostTime:)`](setrate(__time_athosttime_)~012339.md) — Sets the playback rate and the relationship between the current time and host time.
- [`rateDidChangeNotification`](ratedidchangenotification.md) — The synchronizer’s rendering rate changed.
- [`delaysRateChangeUntilHasSufficientMediaData`](delaysratechangeuntilhassufficientmediadata.md) — A Boolean value that Indicates whether the playback should start immediately on rate change requests.
