---
title: "intendedSpatialAudioExperience"
path: /documentation/avfoundation/avplayer/intendedspatialaudioexperience-3uy8g
url: https://developer.apple.com/documentation/avfoundation/avplayer/intendedspatialaudioexperience-3uy8g
kind: property
module: AVFoundation
platforms: "visionOS 26.0+"
---

# intendedSpatialAudioExperience

*Instance Property*

The AVPlayer’s intended spatial audio experience.

**Availability:** visionOS 26.0+

```occ
@property (nonatomic, copy) CASpatialAudioExperience * intendedSpatialAudioExperience;
```

## Discussion

The default value of CAAutomaticSpatialAudio means the player uses its AVAudioSession’s intended spatial experience. If the anchoring strategy is impossible (e.g. it uses a destroyed UIScene’s identifier), the player follows a “front” anchoring strategy instead.

## See Also

### Configuring audio behavior

- [`volume`](volume.md) — The audio playback volume for the player.
- [`isMuted`](ismuted.md) — A Boolean value that indicates whether the audio output of the player is muted.
- [`allowedAudioSpatializationFormats`](../avplayeritem/allowedaudiospatializationformats.md) — The source audio channel layouts the player item supports for spatialization.
- [`isAudioSpatializationAllowed`](../avplayeritem/isaudiospatializationallowed.md) — A Boolean value that indicates whether the player item allows spatialized audio playback. *(deprecated)*
- [`audioOutputSuppressedDueToNonMixableAudioRoute`](audiooutputsuppressedduetononmixableaudioroute.md) — Whether the player’s audio output is suppressed due to being on a non-mixable audio route.
