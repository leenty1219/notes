---
title: "delaysRateChangeUntilHasSufficientMediaData"
path: /documentation/avfoundation/avsamplebufferrendersynchronizer/delaysratechangeuntilhassufficientmediadata
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferrendersynchronizer/delaysratechangeuntilhassufficientmediadata
kind: property
module: AVFoundation
platforms: "iOS 14.5+, iPadOS 14.5+, Mac Catalyst 14.5+, macOS 11.3+, tvOS 14.5+, visionOS 1.0+, watchOS 7.4+"
---

# delaysRateChangeUntilHasSufficientMediaData

*Instance Property*

A Boolean value that Indicates whether the playback should start immediately on rate change requests.

**Availability:** iOS 14.5+, iPadOS 14.5+, Mac Catalyst 14.5+, macOS 11.3+, tvOS 14.5+, visionOS 1.0+, watchOS 7.4+

```swift
var delaysRateChangeUntilHasSufficientMediaData: Bool { get set }
```

## See Also

### Accessing time information

- [`currentTime()`](currenttime().md) — Returns the current time of the synchronizer.
- [`timebase`](timebase.md) — The synchronizer’s rendering timebase which determines how it interprets timestamps.
- [`rate`](rate.md) — The current playback rate.
- [`setRate(_:time:)`](setrate(__time_)~f294af.md) — Sets the renderer’s time and rate.
- [`setRate(_:time:atHostTime:)`](setrate(__time_athosttime_)~012339.md) — Sets the playback rate and the relationship between the current time and host time.
- [`rateDidChangeNotification`](ratedidchangenotification.md) — The synchronizer’s rendering rate changed.
