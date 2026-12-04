---
title: "setRate(_:time:atHostTime:)"
path: /documentation/avfoundation/avsamplebufferrendersynchronizer/setrate(_:time:athosttime:)
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferrendersynchronizer/setrate(_:time:athosttime:)
kind: method
module: AVFoundation
platforms: "iOS 14.5+, iPadOS 14.5+, Mac Catalyst 14.5+, macOS 11.3+, tvOS 14.5+, visionOS 1.0+, watchOS 7.4+"
---

# setRate(_:time:atHostTime:)

*Instance Method*

Sets the playback rate and the relationship between the current time and host time.

**Availability:** iOS 14.5+, iPadOS 14.5+, Mac Catalyst 14.5+, macOS 11.3+, tvOS 14.5+, visionOS 1.0+, watchOS 7.4+

```swift
func setRate(_ rate: Float, time: CMTime, atHostTime hostTime: CMTime)
```

## Parameters

- `rate`: A new timebase rate. This value must be greater than or equal to `0.0`.
- `time`: A new timebase time. This value must be greater than or equal to [`zero`](../../coremedia/cmtime/zero.md), or [`invalid`](../../coremedia/cmtime/invalid.md).
- `hostTime`: A new host time. This value must be greater than or equal to [`zero`](../../coremedia/cmtime/zero.md), or [`invalid`](../../coremedia/cmtime/invalid.md).

## See Also

### Accessing time information

- [`currentTime()`](currenttime().md) — Returns the current time of the synchronizer.
- [`timebase`](timebase.md) — The synchronizer’s rendering timebase which determines how it interprets timestamps.
- [`rate`](rate.md) — The current playback rate.
- [`setRate(_:time:)`](setrate(__time_)~f294af.md) — Sets the renderer’s time and rate.
- [`rateDidChangeNotification`](ratedidchangenotification.md) — The synchronizer’s rendering rate changed.
- [`delaysRateChangeUntilHasSufficientMediaData`](delaysratechangeuntilhassufficientmediadata.md) — A Boolean value that Indicates whether the playback should start immediately on rate change requests.
