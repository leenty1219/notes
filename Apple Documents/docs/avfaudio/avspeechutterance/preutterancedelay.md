---
title: "preUtteranceDelay"
path: /documentation/avfaudio/avspeechutterance/preutterancedelay
url: https://developer.apple.com/documentation/avfaudio/avspeechutterance/preutterancedelay
kind: property
module: AVFAudio
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# preUtteranceDelay

*Instance Property*

The amount of time the speech synthesizer pauses before speaking the utterance.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var preUtteranceDelay: TimeInterval { get set }
```

## Discussion

When multiple utterances exist in the queue, the speech synthesizer pauses a minimum amount of time equal to the sum of the current utterance’s [`postUtteranceDelay`](postutterancedelay.md) and the next utterance’s `preUtteranceDelay`.

## See Also

### Configuring utterance timing

- [`rate`](rate.md) — The rate the speech synthesizer uses when speaking the utterance.
- [`AVSpeechUtteranceMinimumSpeechRate`](../avspeechutteranceminimumspeechrate.md) — The minimum rate the speech synthesizer uses when speaking an utterance.
- [`AVSpeechUtteranceMaximumSpeechRate`](../avspeechutterancemaximumspeechrate.md) — The maximum rate the speech synthesizer uses when speaking an utterance.
- [`AVSpeechUtteranceDefaultSpeechRate`](../avspeechutterancedefaultspeechrate.md) — The default rate the speech synthesizer uses when speaking an utterance.
- [`postUtteranceDelay`](postutterancedelay.md) — The amount of time the speech synthesizer pauses after speaking an utterance before handling the next utterance in the queue.
