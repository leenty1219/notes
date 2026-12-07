---
title: "speechSynthesizer(_:didStart:)"
path: /documentation/avfaudio/avspeechsynthesizerdelegate/speechsynthesizer(_:didstart:)
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesizerdelegate/speechsynthesizer(_:didstart:)
kind: method
module: AVFAudio
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 7.0+, visionOS 1.0+, watchOS 1.0+"
---

# speechSynthesizer(_:didStart:)

*Instance Method*

Tells the delegate when the synthesizer begins speaking an utterance.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 7.0+, visionOS 1.0+, watchOS 1.0+

```swift
optional func speechSynthesizer(_ synthesizer: AVSpeechSynthesizer, didStart utterance: AVSpeechUtterance)
```

## Parameters

- `synthesizer`: The speech synthesizer that starts speaking the utterance.
- `utterance`: The utterance that the speech synthesizer starts speaking.

## Discussion

If the utterance’s [`preUtteranceDelay`](../avspeechutterance/preutterancedelay.md) property is greater than zero, the system calls this method after the delay completes and speech begins.

## See Also

### Responding to speech synthesis events

- [`speechSynthesizer(_:willSpeakRangeOfSpeechString:utterance:)`](speechsynthesizer(__willspeakrangeofspeechstring_utterance_)~f9f5a8.md) — Tells the delegate when the synthesizer is about to speak a portion of an utterance’s text.
- [`speechSynthesizer(_:willSpeak:utterance:)`](speechsynthesizer(__willspeak_utterance_)~070051.md) — Tells the delegate when the synthesizer is about to speak a marker of an utterance’s text.
- [`speechSynthesizer(_:didPause:)`](speechsynthesizer(__didpause_)~737ebf.md) — Tells the delegate when the synthesizer pauses while speaking an utterance.
- [`speechSynthesizer(_:didContinue:)`](speechsynthesizer(__didcontinue_)~4a0140.md) — Tells the delegate when the synthesizer resumes speaking an utterance after pausing.
- [`speechSynthesizer(_:didFinish:)`](speechsynthesizer(__didfinish_)~0d8422.md) — Tells the delegate when the synthesizer finishes speaking an utterance.
- [`speechSynthesizer(_:didCancel:)`](speechsynthesizer(__didcancel_)~5f8b0a.md) — Tells the delegate when the synthesizer cancels speaking an utterance.
