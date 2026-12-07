---
title: "eligibleForHDRPlaybackDidChangeNotification"
path: /documentation/avfoundation/avplayer/eligibleforhdrplaybackdidchangenotification
url: https://developer.apple.com/documentation/avfoundation/avplayer/eligibleforhdrplaybackdidchangenotification
kind: property
module: AVFoundation
platforms: "iOS 13.4+, iPadOS 13.4+, Mac Catalyst 13.4+, macOS 10.15+, tvOS 13.4+, visionOS 1.0+"
---

# eligibleForHDRPlaybackDidChangeNotification

*Type Property*

A notification that’s posted whenever HDR playback eligibility changes.

**Availability:** iOS 13.4+, iPadOS 13.4+, Mac Catalyst 13.4+, macOS 10.15+, tvOS 13.4+, visionOS 1.0+

```swift
class let eligibleForHDRPlaybackDidChangeNotification: NSNotification.Name
```

## Discussion

The system may post this notification if a user connects or disconnects a display, or makes other system resource changes.

## See Also

### Determining HDR playback eligibility

- [`eligibleForHDRPlayback`](eligibleforhdrplayback.md) — A Boolean value that indicates whether the current device can present content to an HDR display.
- [`availableHDRModes`](availablehdrmodes.md) — The HDR modes that are available for playback. *(deprecated)*
- [`AVPlayer.HDRMode`](hdrmode.md) — A bitfield type that specifies an HDR mode. *(deprecated)*
