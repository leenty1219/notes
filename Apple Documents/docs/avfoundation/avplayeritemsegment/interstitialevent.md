---
title: "interstitialEvent"
path: /documentation/avfoundation/avplayeritemsegment/interstitialevent
url: https://developer.apple.com/documentation/avfoundation/avplayeritemsegment/interstitialevent
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# interstitialEvent

*Instance Property*

The associated interstitial event for this segment.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
var interstitialEvent: AVPlayerInterstitialEvent? { get }
```

## Discussion

This value is `nil` for segments that represent playback of the primary item.

## See Also

### Inspecting the segment

- [`timeMapping`](timemapping.md) — The time mapping for this segment.
- [`loadedTimeRanges`](loadedtimeranges-879hc.md) — The time ranges for the segment that have media data is readily available.
- [`startDate`](startdate.md) — The date at which a segment starts.
