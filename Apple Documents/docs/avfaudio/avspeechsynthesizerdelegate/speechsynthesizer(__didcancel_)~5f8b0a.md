---
title: "speechSynthesizer(_:didCancel:)"
path: /documentation/avfaudio/avspeechsynthesizerdelegate/speechsynthesizer(_:didcancel:)
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesizerdelegate/speechsynthesizer(_:didcancel:)
kind: method
module: AVFAudio
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 7.0+, visionOS 1.0+, watchOS 1.0+"
---

# speechSynthesizer(_:didCancel:)

*Instance Method*

Tells the delegate when the synthesizer cancels speaking an utterance.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 7.0+, visionOS 1.0+, watchOS 1.0+

```swift
optional func speechSynthesizer(_ synthesizer: AVSpeechSynthesizer, didCancel utterance: AVSpeechUtterance)
```

## Parameters

- `synthesizer`: The speech synthesizer that cancels speaking the utterance.
- `utterance`: The utterance that the speech synthesizer cancels speaking.

## Discussion

The system only calls this method if a speech synthesizer is speaking an utterance and the system calls its [`stopSpeaking(at:)`](../avspeechsynthesizer/stopspeaking(at_)~10ad59.md) method. The system doesn’t call this method if the synthesizer is in a delay between utterances when speech stops, and it doesn’t call it for unspoken utterances.

## See Also

### Responding to speech synthesis events

- [`speechSynthesizer(_:didStart:)`](speechsynthesizer(__didstart_)~e3ea96.md) — Tells the delegate when the synthesizer begins speaking an utterance.
- [`speechSynthesizer(_:willSpeakRangeOfSpeechString:utterance:)`](speechsynthesizer(__willspeakrangeofspeechstring_utterance_)~f9f5a8.md) — Tells the delegate when the synthesizer is about to speak a portion of an utterance’s text.
- [`speechSynthesizer(_:willSpeak:utterance:)`](speechsynthesizer(__willspeak_utterance_)~070051.md) — Tells the delegate when the synthesizer is about to speak a marker of an utterance’s text.
- [`speechSynthesizer(_:didPause:)`](speechsynthesizer(__didpause_)~737ebf.md) — Tells the delegate when the synthesizer pauses while speaking an utterance.
- [`speechSynthesizer(_:didContinue:)`](speechsynthesizer(__didcontinue_)~4a0140.md) — Tells the delegate when the synthesizer resumes speaking an utterance after pausing.
- [`speechSynthesizer(_:didFinish:)`](speechsynthesizer(__didfinish_)~0d8422.md) — Tells the delegate when the synthesizer finishes speaking an utterance.
