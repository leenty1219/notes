---
title: "recommendedTimeOffsetFromLive"
path: /documentation/avfoundation/avplayeritem/recommendedtimeoffsetfromlive
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/recommendedtimeoffsetfromlive
kind: property
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# recommendedTimeOffsetFromLive

*Instance Property*

A recommended time offset from the live time based on observed network conditions.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
nonisolated var recommendedTimeOffsetFromLive: CMTime { get }
```

## Discussion

For nonlive stream content, the value is [`invalid`](../../coremedia/cmtime/invalid.md).

## See Also

### Managing time offsets

- [`automaticallyPreservesTimeOffsetFromLive`](automaticallypreservestimeoffsetfromlive.md) — A Boolean value that indicates whether the player preserves its time offset from the live time after a buffering operation.
- [`configuredTimeOffsetFromLive`](configuredtimeoffsetfromlive.md) — A time value that indicates the offset from the live time to start playback, or resume playback after a seek to positive infinity.
