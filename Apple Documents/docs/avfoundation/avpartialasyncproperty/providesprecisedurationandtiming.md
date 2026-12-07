---
title: "providesPreciseDurationAndTiming"
path: /documentation/avfoundation/avpartialasyncproperty/providesprecisedurationandtiming
url: https://developer.apple.com/documentation/avfoundation/avpartialasyncproperty/providesprecisedurationandtiming
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# providesPreciseDurationAndTiming

*Type Property*

A Boolean value that indicates whether the asset provides precise duration and timing.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var providesPreciseDurationAndTiming: AVAsyncProperty<Root, Bool> { get }
```

## Discussion

Use the [`load(_:isolation:)`](../avasynchronouskeyvalueloading/load(__isolation_)~97ee9f.md) method to retrieve the property value.

This property value is [`true`](../../swift/true.md) if you initialized the asset with the [`AVURLAssetPreferPreciseDurationAndTimingKey`](../avurlassetpreferprecisedurationandtimingkey.md) initialization option, otherwise it’s [`false`](../../swift/false.md).

> **Note**
>
>  If calculating precise duration and timing isn’t possible for the media resources that the URL references, the value of this property is [`false`](../../swift/false.md), even if you requested otherwise.

## See Also

### Loading duration and timing

- [`duration`](duration.md) — A time value that represents the duration of the asset.
- [`minimumTimeOffsetFromLive`](minimumtimeoffsetfromlive.md) — A time value that indicates how closely playback follows the latest live stream content.
