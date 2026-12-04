---
title: "outputChannels"
path: /documentation/avfaudio/avspeechsynthesizer/outputchannels
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesizer/outputchannels
kind: property
module: AVFAudio
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# outputChannels

*Instance Property*

An array of audio session channels to route generated speech.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
var outputChannels: [AVAudioSessionChannelDescription]? { get set }
```

## Discussion

The system replicates speech audio to each audio session channel.

## See Also

### Directing speech output

- [`usesApplicationAudioSession`](usesapplicationaudiosession.md) — A Boolean value that specifies whether the app manages the audio session.
- [`mixToTelephonyUplink`](mixtotelephonyuplink.md) — A Boolean value that specifies whether to send synthesized speech to an active call.
- [`write(_:toBufferCallback:)`](write(__tobuffercallback_)~578102.md) — Generates speech for the utterance and invokes the callback with the audio buffer.
- [`AVSpeechSynthesizer.BufferCallback`](buffercallback.md) — A type that defines a callback that receives a buffer of generated speech.
- [`write(_:toBufferCallback:toMarkerCallback:)`](write(__tobuffercallback_tomarkercallback_)~067406.md) — Generates audio buffers and associated metadata for storage or further speech synthesis processing.
- [`AVSpeechSynthesizer.MarkerCallback`](markercallback.md) — A type that defines a callback that receives speech markers.
- [`AVSpeechSynthesisMarker`](../avspeechsynthesismarker.md) — An object that contains information about the synthesized audio.
