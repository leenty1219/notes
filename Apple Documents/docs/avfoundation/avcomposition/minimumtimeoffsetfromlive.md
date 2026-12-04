---
title: "minimumTimeOffsetFromLive"
path: /documentation/avfoundation/avcomposition/minimumtimeoffsetfromlive
url: https://developer.apple.com/documentation/avfoundation/avcomposition/minimumtimeoffsetfromlive
kind: property
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# minimumTimeOffsetFromLive

*Instance Property*

A time value that indicates how closely playback follows the latest live stream content.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var minimumTimeOffsetFromLive: CMTime { get }
```

## Discussion

This property value is only valid when working with live streaming content. For non-live assets, this property value is [`invalid`](../../coremedia/cmtime/invalid.md).

## See Also

### Accessing duration and timing

- [`duration`](duration.md) — A time value that indicates the asset’s duration.
- [`providesPreciseDurationAndTiming`](providesprecisedurationandtiming.md) — A Boolean value that indicates whether the asset provides precise duration and timing.
