---
title: "usesApplicationAudioSession"
path: /documentation/avfaudio/avspeechsynthesizer/usesapplicationaudiosession
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesizer/usesapplicationaudiosession
kind: property
module: AVFAudio
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# usesApplicationAudioSession

*Instance Property*

A Boolean value that specifies whether the app manages the audio session.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var usesApplicationAudioSession: Bool { get set }
```

## Discussion

If you set this value to [`false`](../../swift/false.md), the system creates a separate audio session to automatically manage speech, interruptions, and mixing and ducking the speech with other audio sources.

## See Also

### Directing speech output

- [`mixToTelephonyUplink`](mixtotelephonyuplink.md) — A Boolean value that specifies whether to send synthesized speech to an active call.
- [`outputChannels`](outputchannels.md) — An array of audio session channels to route generated speech.
- [`write(_:toBufferCallback:)`](write(__tobuffercallback_)~578102.md) — Generates speech for the utterance and invokes the callback with the audio buffer.
- [`AVSpeechSynthesizer.BufferCallback`](buffercallback.md) — A type that defines a callback that receives a buffer of generated speech.
- [`write(_:toBufferCallback:toMarkerCallback:)`](write(__tobuffercallback_tomarkercallback_)~067406.md) — Generates audio buffers and associated metadata for storage or further speech synthesis processing.
- [`AVSpeechSynthesizer.MarkerCallback`](markercallback.md) — A type that defines a callback that receives speech markers.
- [`AVSpeechSynthesisMarker`](../avspeechsynthesismarker.md) — An object that contains information about the synthesized audio.
