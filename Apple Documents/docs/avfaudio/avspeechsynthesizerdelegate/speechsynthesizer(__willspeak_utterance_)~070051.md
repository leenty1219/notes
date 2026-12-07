---
title: "speechSynthesizer(_:willSpeak:utterance:)"
path: /documentation/avfaudio/avspeechsynthesizerdelegate/speechsynthesizer(_:willspeak:utterance:)
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesizerdelegate/speechsynthesizer(_:willspeak:utterance:)
kind: method
module: AVFAudio
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# speechSynthesizer(_:willSpeak:utterance:)

*Instance Method*

Tells the delegate when the synthesizer is about to speak a marker of an utterance’s text.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
optional func speechSynthesizer(_ synthesizer: AVSpeechSynthesizer, willSpeak marker: AVSpeechSynthesisMarker, utterance: AVSpeechUtterance)
```

## Parameters

- `synthesizer`: The speech synthesizer that’s about to speak a marker of an utterance.
- `marker`: The synthesized audio that the speech synthesizer is about to speak.
- `utterance`: The utterance that the speech synthesizer pauses speaking.

## See Also

### Responding to speech synthesis events

- [`speechSynthesizer(_:didStart:)`](speechsynthesizer(__didstart_)~e3ea96.md) — Tells the delegate when the synthesizer begins speaking an utterance.
- [`speechSynthesizer(_:willSpeakRangeOfSpeechString:utterance:)`](speechsynthesizer(__willspeakrangeofspeechstring_utterance_)~f9f5a8.md) — Tells the delegate when the synthesizer is about to speak a portion of an utterance’s text.
- [`speechSynthesizer(_:didPause:)`](speechsynthesizer(__didpause_)~737ebf.md) — Tells the delegate when the synthesizer pauses while speaking an utterance.
- [`speechSynthesizer(_:didContinue:)`](speechsynthesizer(__didcontinue_)~4a0140.md) — Tells the delegate when the synthesizer resumes speaking an utterance after pausing.
- [`speechSynthesizer(_:didFinish:)`](speechsynthesizer(__didfinish_)~0d8422.md) — Tells the delegate when the synthesizer finishes speaking an utterance.
- [`speechSynthesizer(_:didCancel:)`](speechsynthesizer(__didcancel_)~5f8b0a.md) — Tells the delegate when the synthesizer cancels speaking an utterance.
