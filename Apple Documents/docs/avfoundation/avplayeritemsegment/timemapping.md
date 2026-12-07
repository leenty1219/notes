---
title: "timeMapping"
path: /documentation/avfoundation/avplayeritemsegment/timemapping
url: https://developer.apple.com/documentation/avfoundation/avplayeritemsegment/timemapping
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# timeMapping

*Instance Property*

The time mapping for this segment.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
var timeMapping: CMTimeMapping { get }
```

## Discussion

The time mapping’s source time range represents the start time and duration in the segment source’s timeline, either the primary item or interstitial event. The target time range represents the start time and duration in the integrated timeline. For interstitial events that occupy a single point, the target’s duration is [`zero`](../../coremedia/cmtime/zero.md).

## See Also

### Inspecting the segment

- [`loadedTimeRanges`](loadedtimeranges-879hc.md) — The time ranges for the segment that have media data is readily available.
- [`startDate`](startdate.md) — The date at which a segment starts.
- [`interstitialEvent`](interstitialevent.md) — The associated interstitial event for this segment.
