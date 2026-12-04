---
title: "isAudioSpatializationAllowed"
path: /documentation/avfoundation/avplayeritem/isaudiospatializationallowed
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/isaudiospatializationallowed
kind: property
module: AVFoundation
platforms: "iOS 13.0+ (deprecated 18.0), iPadOS 13.0+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.15+ (deprecated 15.0)"
---

# isAudioSpatializationAllowed

*Instance Property*

A Boolean value that indicates whether the player item allows spatialized audio playback.

**Availability:** iOS 13.0+ (deprecated 18.0), iPadOS 13.0+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.15+ (deprecated 15.0)

```swift
var isAudioSpatializationAllowed: Bool { get set }
```

## See Also

### Configuring audio behavior

- [`volume`](../avplayer/volume.md) — The audio playback volume for the player.
- [`isMuted`](../avplayer/ismuted.md) — A Boolean value that indicates whether the audio output of the player is muted.
- [`allowedAudioSpatializationFormats`](allowedaudiospatializationformats.md) — The source audio channel layouts the player item supports for spatialization.
- [`audioOutputSuppressedDueToNonMixableAudioRoute`](../avplayer/audiooutputsuppressedduetononmixableaudioroute.md) — Whether the player’s audio output is suppressed due to being on a non-mixable audio route.
- [`intendedSpatialAudioExperience`](../avplayer/intendedspatialaudioexperience-1bd87.md) — The player’s intended Spatial Audio experience.
