---
title: "AVSpeechUtteranceMaximumSpeechRate"
path: /documentation/avfaudio/avspeechutterancemaximumspeechrate
url: https://developer.apple.com/documentation/avfaudio/avspeechutterancemaximumspeechrate
kind: var
module: AVFAudio
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 7.0+, visionOS 1.0+, watchOS 1.0+"
---

# AVSpeechUtteranceMaximumSpeechRate

*Global Variable*

The maximum rate the speech synthesizer uses when speaking an utterance.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 7.0+, visionOS 1.0+, watchOS 1.0+

```swift
let AVSpeechUtteranceMaximumSpeechRate: Float
```

## Discussion

The speech rate is a decimal representation.

## See Also

### Configuring utterance timing

- [`rate`](avspeechutterance/rate.md) — The rate the speech synthesizer uses when speaking the utterance.
- [`AVSpeechUtteranceMinimumSpeechRate`](avspeechutteranceminimumspeechrate.md) — The minimum rate the speech synthesizer uses when speaking an utterance.
- [`AVSpeechUtteranceDefaultSpeechRate`](avspeechutterancedefaultspeechrate.md) — The default rate the speech synthesizer uses when speaking an utterance.
- [`preUtteranceDelay`](avspeechutterance/preutterancedelay.md) — The amount of time the speech synthesizer pauses before speaking the utterance.
- [`postUtteranceDelay`](avspeechutterance/postutterancedelay.md) — The amount of time the speech synthesizer pauses after speaking an utterance before handling the next utterance in the queue.
