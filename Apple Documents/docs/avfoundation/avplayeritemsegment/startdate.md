---
title: "startDate"
path: /documentation/avfoundation/avplayeritemsegment/startdate
url: https://developer.apple.com/documentation/avfoundation/avplayeritemsegment/startdate
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# startDate

*Instance Property*

The date at which a segment starts.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
var startDate: Date? { get }
```

## Discussion

This value is `nil` if the primary item doesn’t contain dates.

## See Also

### Inspecting the segment

- [`timeMapping`](timemapping.md) — The time mapping for this segment.
- [`loadedTimeRanges`](loadedtimeranges-879hc.md) — The time ranges for the segment that have media data is readily available.
- [`interstitialEvent`](interstitialevent.md) — The associated interstitial event for this segment.
