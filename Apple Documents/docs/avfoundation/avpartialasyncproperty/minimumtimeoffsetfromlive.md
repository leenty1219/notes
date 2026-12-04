---
title: "minimumTimeOffsetFromLive"
path: /documentation/avfoundation/avpartialasyncproperty/minimumtimeoffsetfromlive
url: https://developer.apple.com/documentation/avfoundation/avpartialasyncproperty/minimumtimeoffsetfromlive
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# minimumTimeOffsetFromLive

*Type Property*

A time value that indicates how closely playback follows the latest live stream content.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var minimumTimeOffsetFromLive: AVAsyncProperty<Root, CMTime> { get }
```

## Discussion

Use the [`load(_:isolation:)`](../avasynchronouskeyvalueloading/load(__isolation_)~97ee9f.md) method to retrieve the property value.

This property value is only valid when working with live streaming content. For non-live assets, this property value is [`invalid`](../../coremedia/cmtime/invalid.md).

## See Also

### Loading duration and timing

- [`duration`](duration.md) — A time value that represents the duration of the asset.
- [`providesPreciseDurationAndTiming`](providesprecisedurationandtiming.md) — A Boolean value that indicates whether the asset provides precise duration and timing.
