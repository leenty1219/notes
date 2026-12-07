---
title: "isMuted"
path: /documentation/avfoundation/avplayer/ismuted
url: https://developer.apple.com/documentation/avfoundation/avplayer/ismuted
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# isMuted

*Instance Property*

A Boolean value that indicates whether the audio output of the player is muted.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
nonisolated var isMuted: Bool { get set }
```

## See Also

### Configuring audio behavior

- [`volume`](volume.md) — The audio playback volume for the player.
- [`allowedAudioSpatializationFormats`](../avplayeritem/allowedaudiospatializationformats.md) — The source audio channel layouts the player item supports for spatialization.
- [`isAudioSpatializationAllowed`](../avplayeritem/isaudiospatializationallowed.md) — A Boolean value that indicates whether the player item allows spatialized audio playback. *(deprecated)*
- [`audioOutputSuppressedDueToNonMixableAudioRoute`](audiooutputsuppressedduetononmixableaudioroute.md) — Whether the player’s audio output is suppressed due to being on a non-mixable audio route.
- [`intendedSpatialAudioExperience`](intendedspatialaudioexperience-1bd87.md) — The player’s intended Spatial Audio experience.
