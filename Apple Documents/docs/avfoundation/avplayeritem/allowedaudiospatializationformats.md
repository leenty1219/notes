---
title: "allowedAudioSpatializationFormats"
path: /documentation/avfoundation/avplayeritem/allowedaudiospatializationformats
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/allowedaudiospatializationformats
kind: property
module: AVFoundation
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 15.0+, visionOS 1.0+"
---

# allowedAudioSpatializationFormats

*Instance Property*

The source audio channel layouts the player item supports for spatialization.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 15.0+, visionOS 1.0+

```swift
nonisolated var allowedAudioSpatializationFormats: AVAudioSpatializationFormats { get set }
```

## Discussion

Spatialization uses psychoacoustic methods to create a more immersive audio experience when playing content on specialized headphones and speaker arrangements.

The default value for video content is [`monoStereoAndMultichannel`](../avaudiospatializationformats/monostereoandmultichannel.md), and [`multichannel`](../avaudiospatializationformats/multichannel.md) for audio-only content. Your app can set a preferred spatialization format, but a user can change the audio spatialization behavior in Control Center.

This property isn’t key-value observable.

> **Important**
>
>  It’s incorrect to render binaural recordings with spatialization. Content tagged with a binaural channel layout ignores this property value.

## See Also

### Configuring audio behavior

- [`volume`](../avplayer/volume.md) — The audio playback volume for the player.
- [`isMuted`](../avplayer/ismuted.md) — A Boolean value that indicates whether the audio output of the player is muted.
- [`isAudioSpatializationAllowed`](isaudiospatializationallowed.md) — A Boolean value that indicates whether the player item allows spatialized audio playback. *(deprecated)*
- [`audioOutputSuppressedDueToNonMixableAudioRoute`](../avplayer/audiooutputsuppressedduetononmixableaudioroute.md) — Whether the player’s audio output is suppressed due to being on a non-mixable audio route.
- [`intendedSpatialAudioExperience`](../avplayer/intendedspatialaudioexperience-1bd87.md) — The player’s intended Spatial Audio experience.
