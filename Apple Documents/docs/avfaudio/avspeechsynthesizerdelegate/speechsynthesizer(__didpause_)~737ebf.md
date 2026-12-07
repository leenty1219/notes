---
title: "speechSynthesizer(_:didPause:)"
path: /documentation/avfaudio/avspeechsynthesizerdelegate/speechsynthesizer(_:didpause:)
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesizerdelegate/speechsynthesizer(_:didpause:)
kind: method
module: AVFAudio
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 7.0+, visionOS 1.0+, watchOS 1.0+"
---

# speechSynthesizer(_:didPause:)

*Instance Method*

Tells the delegate when the synthesizer pauses while speaking an utterance.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 7.0+, visionOS 1.0+, watchOS 1.0+

```swift
optional func speechSynthesizer(_ synthesizer: AVSpeechSynthesizer, didPause utterance: AVSpeechUtterance)
```

## Parameters

- `synthesizer`: The speech synthesizer that pauses speaking the utterance.
- `utterance`: The utterance that the speech synthesizer pauses speaking.

## Discussion

The system only calls this method if a speech synthesizer is speaking an utterance and the system calls its [`pauseSpeaking(at:)`](../avspeechsynthesizer/pausespeaking(at_)~74e347.md) method. The system doesn’t call this method if the synthesizer is in a delay between utterances when speech pauses.

## See Also

### Responding to speech synthesis events

- [`speechSynthesizer(_:didStart:)`](speechsynthesizer(__didstart_)~e3ea96.md) — Tells the delegate when the synthesizer begins speaking an utterance.
- [`speechSynthesizer(_:willSpeakRangeOfSpeechString:utterance:)`](speechsynthesizer(__willspeakrangeofspeechstring_utterance_)~f9f5a8.md) — Tells the delegate when the synthesizer is about to speak a portion of an utterance’s text.
- [`speechSynthesizer(_:willSpeak:utterance:)`](speechsynthesizer(__willspeak_utterance_)~070051.md) — Tells the delegate when the synthesizer is about to speak a marker of an utterance’s text.
- [`speechSynthesizer(_:didContinue:)`](speechsynthesizer(__didcontinue_)~4a0140.md) — Tells the delegate when the synthesizer resumes speaking an utterance after pausing.
- [`speechSynthesizer(_:didFinish:)`](speechsynthesizer(__didfinish_)~0d8422.md) — Tells the delegate when the synthesizer finishes speaking an utterance.
- [`speechSynthesizer(_:didCancel:)`](speechsynthesizer(__didcancel_)~5f8b0a.md) — Tells the delegate when the synthesizer cancels speaking an utterance.
