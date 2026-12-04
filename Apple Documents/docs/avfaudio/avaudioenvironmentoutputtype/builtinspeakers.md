---
title: "AVAudioEnvironmentOutputType.builtInSpeakers"
path: /documentation/avfaudio/avaudioenvironmentoutputtype/builtinspeakers
url: https://developer.apple.com/documentation/avfaudio/avaudioenvironmentoutputtype/builtinspeakers
kind: case
module: AVFAudio
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# AVAudioEnvironmentOutputType.builtInSpeakers

*Case*

Renders the audio output for built-in speakers on the current hardware.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
case builtInSpeakers
```

## Discussion

The output isn’t suitable for playback on other hardware.

In iOS devices, the rendering can be specific to device orientation. Manual rendering modes may not provide the rendering you expect if the device orientation changes between rendering the audio and playing it back.

## See Also

### Choosing an output type

- [`AVAudioEnvironmentOutputType.auto`](auto.md) — Automatically detects the playback route and picks the correct output.
- [`AVAudioEnvironmentOutputType.headphones`](headphones.md) — Renders the audio output for headphones.
- [`AVAudioEnvironmentOutputType.externalSpeakers`](externalspeakers.md) — Renders the audio output for external speakers according to the audio environment node’s output channel layout.
