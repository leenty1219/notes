---
title: "timebase"
path: /documentation/avfoundation/avsamplebufferrendersynchronizer/timebase
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferrendersynchronizer/timebase
kind: property
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# timebase

*Instance Property*

The synchronizer’s rendering timebase which determines how it interprets timestamps.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
var timebase: CMTimebase { get }
```

## Discussion

The default for this property is the clock for an added [`AVSampleBufferAudioRenderer`](../avsamplebufferaudiorenderer.md) object. If you haven’t added a renderer, the timebase is the system host clock.

## See Also

### Accessing time information

- [`currentTime()`](currenttime().md) — Returns the current time of the synchronizer.
- [`rate`](rate.md) — The current playback rate.
- [`setRate(_:time:)`](setrate(__time_)~f294af.md) — Sets the renderer’s time and rate.
- [`setRate(_:time:atHostTime:)`](setrate(__time_athosttime_)~012339.md) — Sets the playback rate and the relationship between the current time and host time.
- [`rateDidChangeNotification`](ratedidchangenotification.md) — The synchronizer’s rendering rate changed.
- [`delaysRateChangeUntilHasSufficientMediaData`](delaysratechangeuntilhassufficientmediadata.md) — A Boolean value that Indicates whether the playback should start immediately on rate change requests.
