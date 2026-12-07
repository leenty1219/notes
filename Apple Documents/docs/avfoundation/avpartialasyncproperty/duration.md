---
title: "duration"
path: /documentation/avfoundation/avpartialasyncproperty/duration
url: https://developer.apple.com/documentation/avfoundation/avpartialasyncproperty/duration
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# duration

*Type Property*

A time value that represents the duration of the asset.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var duration: AVAsyncProperty<Root, CMTime> { get }
```

## Discussion

Use the [`load(_:isolation:)`](../avasynchronouskeyvalueloading/load(__isolation_)~97ee9f.md) method to retrieve the property value.

If the value of [`providesPreciseDurationAndTiming`](providesprecisedurationandtiming.md) is [`false`](../../swift/false.md), the asset returns a best-available estimate of the duration. You can specify your preferred degree of precision for timing-related properties when you create an [`AVURLAsset`](../avurlasset.md) by passing a value for the [`AVURLAssetPreferPreciseDurationAndTimingKey`](../avurlassetpreferprecisedurationandtimingkey.md) initialization option.

## See Also

### Loading duration and timing

- [`providesPreciseDurationAndTiming`](providesprecisedurationandtiming.md) — A Boolean value that indicates whether the asset provides precise duration and timing.
- [`minimumTimeOffsetFromLive`](minimumtimeoffsetfromlive.md) — A time value that indicates how closely playback follows the latest live stream content.
