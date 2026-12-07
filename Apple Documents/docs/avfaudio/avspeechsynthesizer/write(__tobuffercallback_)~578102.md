---
title: "write(_:toBufferCallback:)"
path: /documentation/avfaudio/avspeechsynthesizer/write(_:tobuffercallback:)
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesizer/write(_:tobuffercallback:)
kind: method
module: AVFAudio
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# write(_:toBufferCallback:)

*Instance Method*

Generates speech for the utterance and invokes the callback with the audio buffer.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func write(_ utterance: AVSpeechUtterance, toBufferCallback bufferCallback: @escaping AVSpeechSynthesizer.BufferCallback)
```

## Parameters

- `utterance`: The utterance for synthesizing speech.
- `bufferCallback`: The system calls this closure with the generated audio buffer.

## Discussion

Call this method to receive audio buffers to store or further process synthesized speech.

## See Also

### Directing speech output

- [`usesApplicationAudioSession`](usesapplicationaudiosession.md) — A Boolean value that specifies whether the app manages the audio session.
- [`mixToTelephonyUplink`](mixtotelephonyuplink.md) — A Boolean value that specifies whether to send synthesized speech to an active call.
- [`outputChannels`](outputchannels.md) — An array of audio session channels to route generated speech.
- [`AVSpeechSynthesizer.BufferCallback`](buffercallback.md) — A type that defines a callback that receives a buffer of generated speech.
- [`write(_:toBufferCallback:toMarkerCallback:)`](write(__tobuffercallback_tomarkercallback_)~067406.md) — Generates audio buffers and associated metadata for storage or further speech synthesis processing.
- [`AVSpeechSynthesizer.MarkerCallback`](markercallback.md) — A type that defines a callback that receives speech markers.
- [`AVSpeechSynthesisMarker`](../avspeechsynthesismarker.md) — An object that contains information about the synthesized audio.
