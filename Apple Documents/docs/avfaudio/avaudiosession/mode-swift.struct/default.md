---
title: "default"
path: /documentation/avfaudio/avaudiosession/mode-swift.struct/default
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/mode-swift.struct/default
kind: property
module: AVFAudio
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# default

*Type Property*

The default audio session mode.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let `default`: AVAudioSession.Mode
```

## Discussion

You can use this mode with every audio session category.

## See Also

### Getting standard session modes

- [`dualRoute`](dualroute.md) — A mode that provides simultaneous use of the built-in microphone/speaker and a secondary audio device that supports input and output.
- [`gameChat`](gamechat.md) — A mode that the GameKit framework sets on behalf of an application that uses GameKit’s voice chat service.
- [`measurement`](measurement.md) — A mode that indicates that your app is performing measurement of audio input or output.
- [`moviePlayback`](movieplayback.md) — A mode that indicates that your app is playing back movie content.
- [`shortFormVideo`](shortformvideo.md) — Appropriate for applications playing short-form video content.
- [`spokenAudio`](spokenaudio.md) — A mode used for continuous spoken audio to pause the audio when another app plays a short audio prompt.
- [`videoChat`](videochat.md) — A mode that indicates that your app is engaging in online video conferencing.
- [`videoRecording`](videorecording.md) — A mode that indicates that your app is recording a movie.
- [`voiceChat`](voicechat.md) — A mode that indicates that your app is performing two-way voice communication, such as using Voice over Internet Protocol (VoIP).
- [`voicePrompt`](voiceprompt.md) — A mode that indicates that your app plays audio using text-to-speech.
