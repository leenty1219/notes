---
title: "intendedSpatialAudioExperience"
path: /documentation/avfoundation/avplayer/intendedspatialaudioexperience-1bd87
url: https://developer.apple.com/documentation/avfoundation/avplayer/intendedspatialaudioexperience-1bd87
kind: property
module: AVFoundation
platforms: "visionOS 26.0+"
---

# intendedSpatialAudioExperience

*Instance Property*

The player’s intended Spatial Audio experience.

**Availability:** visionOS 26.0+

```swift
nonisolated var intendedSpatialAudioExperience: any SpatialAudioExperience { get set }
```

## Discussion

If unspecified, the property value defaults to [`CAAutomaticSpatialAudio`](../../audiotoolbox/caautomaticspatialaudio.md).

## See Also

### Configuring audio behavior

- [`volume`](volume.md) — The audio playback volume for the player.
- [`isMuted`](ismuted.md) — A Boolean value that indicates whether the audio output of the player is muted.
- [`allowedAudioSpatializationFormats`](../avplayeritem/allowedaudiospatializationformats.md) — The source audio channel layouts the player item supports for spatialization.
- [`isAudioSpatializationAllowed`](../avplayeritem/isaudiospatializationallowed.md) — A Boolean value that indicates whether the player item allows spatialized audio playback. *(deprecated)*
- [`audioOutputSuppressedDueToNonMixableAudioRoute`](audiooutputsuppressedduetononmixableaudioroute.md) — Whether the player’s audio output is suppressed due to being on a non-mixable audio route.
