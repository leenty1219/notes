---
title: "loadedTimeRanges"
path: /documentation/avfoundation/avplayeritemsegment/loadedtimeranges-2p0fl
url: https://developer.apple.com/documentation/avfoundation/avplayeritemsegment/loadedtimeranges-2p0fl
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# loadedTimeRanges

*Instance Property*

The time ranges for the segment that have media data is readily available.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```occ
@property (readonly) NSArray<NSValue *> * loadedTimeRanges;
```

## Discussion

The loaded time ranges might be discontinuous.

## See Also

### Inspecting the segment

- [`timeMapping`](timemapping.md) — The time mapping for this segment.
- [`startDate`](startdate.md) — The date at which a segment starts.
- [`interstitialEvent`](interstitialevent.md) — The associated interstitial event for this segment.
