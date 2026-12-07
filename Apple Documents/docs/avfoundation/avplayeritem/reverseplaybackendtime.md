---
title: "reversePlaybackEndTime"
path: /documentation/avfoundation/avplayeritem/reverseplaybackendtime
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/reverseplaybackendtime
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# reversePlaybackEndTime

*Instance Property*

The time at which reverse playback ends.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
nonisolated var reversePlaybackEndTime: CMTime { get set }
```

## Discussion

The value indicated the time at which playback should end when the playback rate is negative (see `AVPlayer`’s [`rate`](../avplayer/rate.md) property).

The default value is [`invalid`](../../coremedia/cmtime/invalid.md), which indicates that no end time for reverse playback is specified. In this case, the effective end time for reverse playback is [`zero`](../../coremedia/cmtime/zero.md).

The value of this property has no effect on playback when the rate is positive.

## See Also

### Setting playback boundaries

- [`forwardPlaybackEndTime`](forwardplaybackendtime.md) — The time at which forward playback ends.
