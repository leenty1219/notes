---
title: "AVPlayerAvailableHDRModesDidChangeNotification"
path: /documentation/avfoundation/avplayeravailablehdrmodesdidchangenotification
url: https://developer.apple.com/documentation/avfoundation/avplayeravailablehdrmodesdidchangenotification
kind: var
module: AVFoundation
platforms: "iOS 11.2+ (deprecated 26.0), iPadOS 11.2+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), tvOS 11.2+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0)"
---

# AVPlayerAvailableHDRModesDidChangeNotification

*Global Variable*

A notification that fires whenever availableHDRModes changes.

**Availability:** iOS 11.2+ (deprecated 26.0), iPadOS 11.2+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), tvOS 11.2+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0)

```occ
extern NSNotificationName const AVPlayerAvailableHDRModesDidChangeNotification;
```

## Discussion

This notification fires when a value is added or removed from the list of availableHDRModes. This can be caused by display connection/disconnection or resource changes.

## See Also

### Determining HDR playback eligibility

- [`eligibleForHDRPlayback`](avplayer/eligibleforhdrplayback.md) — A Boolean value that indicates whether the current device can present content to an HDR display.
- [`availableHDRModes`](avplayer/availablehdrmodes.md) — The HDR modes that are available for playback. *(deprecated)*
- [`AVPlayer.HDRMode`](avplayer/hdrmode.md) — A bitfield type that specifies an HDR mode. *(deprecated)*
- [`eligibleForHDRPlaybackDidChangeNotification`](avplayer/eligibleforhdrplaybackdidchangenotification.md) — A notification that’s posted whenever HDR playback eligibility changes.
