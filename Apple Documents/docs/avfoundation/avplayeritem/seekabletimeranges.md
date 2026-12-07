---
title: "seekableTimeRanges"
path: /documentation/avfoundation/avplayeritem/seekabletimeranges
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/seekabletimeranges
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# seekableTimeRanges

*Instance Property*

An array of time ranges within which it is possible to seek.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
nonisolated var seekableTimeRanges: [NSValue] { get }
```

## Discussion

The array contains [`NSValue`](../../foundation/nsvalue.md) objects containing a [`CMTimeRange`](../../coremedia/cmtimerange.md) value indicating the times ranges to which the player item can seek. The time ranges returned may be discontinuous.

## See Also

### Determining available time ranges

- [`loadedTimeRanges`](loadedtimeranges.md) — An array of time ranges indicating media data that is readily available.
