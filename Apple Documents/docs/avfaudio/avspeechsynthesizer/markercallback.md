---
title: "AVSpeechSynthesizer.MarkerCallback"
path: /documentation/avfaudio/avspeechsynthesizer/markercallback
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesizer/markercallback
kind: typealias
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AVSpeechSynthesizer.MarkerCallback

*Type Alias*

A type that defines a callback that receives speech markers.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
typealias MarkerCallback = ([AVSpeechSynthesisMarker]) -> Void
```

## Parameters

- `markers`: An array of speech synthesis markers.

## See Also

### Directing speech output

- [`usesApplicationAudioSession`](usesapplicationaudiosession.md) — A Boolean value that specifies whether the app manages the audio session.
- [`mixToTelephonyUplink`](mixtotelephonyuplink.md) — A Boolean value that specifies whether to send synthesized speech to an active call.
- [`outputChannels`](outputchannels.md) — An array of audio session channels to route generated speech.
- [`write(_:toBufferCallback:)`](write(__tobuffercallback_)~578102.md) — Generates speech for the utterance and invokes the callback with the audio buffer.
- [`AVSpeechSynthesizer.BufferCallback`](buffercallback.md) — A type that defines a callback that receives a buffer of generated speech.
- [`write(_:toBufferCallback:toMarkerCallback:)`](write(__tobuffercallback_tomarkercallback_)~067406.md) — Generates audio buffers and associated metadata for storage or further speech synthesis processing.
- [`AVSpeechSynthesisMarker`](../avspeechsynthesismarker.md) — An object that contains information about the synthesized audio.
