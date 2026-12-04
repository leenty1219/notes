---
title: "eligibleForHDRPlayback"
path: /documentation/avfoundation/avplayer/eligibleforhdrplayback
url: https://developer.apple.com/documentation/avfoundation/avplayer/eligibleforhdrplayback
kind: property
module: AVFoundation
platforms: "iOS 13.4+, iPadOS 13.4+, Mac Catalyst 13.4+, macOS 10.15+, tvOS 13.4+, visionOS 1.0+"
---

# eligibleForHDRPlayback

*Type Property*

A Boolean value that indicates whether the current device can present content to an HDR display.

**Availability:** iOS 13.4+, iPadOS 13.4+, Mac Catalyst 13.4+, macOS 10.15+, tvOS 13.4+, visionOS 1.0+

```swift
nonisolated class var eligibleForHDRPlayback: Bool { get }
```

## Discussion

This property is not key-value observable.

## See Also

### Determining HDR playback eligibility

- [`availableHDRModes`](availablehdrmodes.md) — The HDR modes that are available for playback. *(deprecated)*
- [`AVPlayer.HDRMode`](hdrmode.md) — A bitfield type that specifies an HDR mode. *(deprecated)*
- [`eligibleForHDRPlaybackDidChangeNotification`](eligibleforhdrplaybackdidchangenotification.md) — A notification that’s posted whenever HDR playback eligibility changes.
