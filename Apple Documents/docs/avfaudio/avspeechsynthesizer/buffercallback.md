---
title: "AVSpeechSynthesizer.BufferCallback"
path: /documentation/avfaudio/avspeechsynthesizer/buffercallback
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesizer/buffercallback
kind: typealias
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVSpeechSynthesizer.BufferCallback

*Type Alias*

A type that defines a callback that receives a buffer of generated speech.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias BufferCallback = (AVAudioBuffer) -> Void
```

## See Also

### Directing speech output

- [`usesApplicationAudioSession`](usesapplicationaudiosession.md) — A Boolean value that specifies whether the app manages the audio session.
- [`mixToTelephonyUplink`](mixtotelephonyuplink.md) — A Boolean value that specifies whether to send synthesized speech to an active call.
- [`outputChannels`](outputchannels.md) — An array of audio session channels to route generated speech.
- [`write(_:toBufferCallback:)`](write(__tobuffercallback_)~578102.md) — Generates speech for the utterance and invokes the callback with the audio buffer.
- [`write(_:toBufferCallback:toMarkerCallback:)`](write(__tobuffercallback_tomarkercallback_)~067406.md) — Generates audio buffers and associated metadata for storage or further speech synthesis processing.
- [`AVSpeechSynthesizer.MarkerCallback`](markercallback.md) — A type that defines a callback that receives speech markers.
- [`AVSpeechSynthesisMarker`](../avspeechsynthesismarker.md) — An object that contains information about the synthesized audio.
