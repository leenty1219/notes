---
title: "loadedTimeRanges"
path: /documentation/avfoundation/avplayeritem/loadedtimeranges
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/loadedtimeranges
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# loadedTimeRanges

*Instance Property*

An array of time ranges indicating media data that is readily available.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
nonisolated var loadedTimeRanges: [NSValue] { get }
```

## Discussion

The array contains [`NSValue`](../../foundation/nsvalue.md) objects containing a [`CMTimeRange`](../../coremedia/cmtimerange.md) value indicating the times ranges for which the player item has media data readily available. The time ranges returned may be discontinuous.

## See Also

### Determining available time ranges

- [`seekableTimeRanges`](seekabletimeranges.md) — An array of time ranges within which it is possible to seek.
