---
title: "audioMix"
path: /documentation/avfoundation/avplayeritem/audiomix
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/audiomix
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# audioMix

*Instance Property*

The audio mix parameters to be applied during playback.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
@NSCopying var audioMix: AVAudioMix? { get set }
```

## Discussion

An audio mix can only be used with file-based media and is not supported for use with media served using HTTP Live Streaming.

## See Also

### Configuring audio

- [`audioTimePitchAlgorithm`](audiotimepitchalgorithm.md) — The processing algorithm used to manage audio pitch for scaled audio edits.
- [`allowedAudioSpatializationFormats`](allowedaudiospatializationformats.md) — The source audio channel layouts the player item supports for spatialization.
- [`AVAudioSpatializationFormats`](../avaudiospatializationformats.md) — A structure that defines the spatialization formats that a player item supports.
- [`isAudioSpatializationAllowed`](isaudiospatializationallowed.md) — A Boolean value that indicates whether the player item allows spatialized audio playback. *(deprecated)*
