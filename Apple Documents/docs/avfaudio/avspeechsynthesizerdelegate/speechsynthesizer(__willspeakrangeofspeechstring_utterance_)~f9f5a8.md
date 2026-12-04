---
title: "speechSynthesizer(_:willSpeakRangeOfSpeechString:utterance:)"
path: /documentation/avfaudio/avspeechsynthesizerdelegate/speechsynthesizer(_:willspeakrangeofspeechstring:utterance:)
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesizerdelegate/speechsynthesizer(_:willspeakrangeofspeechstring:utterance:)
kind: method
module: AVFAudio
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 7.0+, visionOS 1.0+, watchOS 1.0+"
---

# speechSynthesizer(_:willSpeakRangeOfSpeechString:utterance:)

*Instance Method*

Tells the delegate when the synthesizer is about to speak a portion of an utterance’s text.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 7.0+, visionOS 1.0+, watchOS 1.0+

```swift
optional func speechSynthesizer(_ synthesizer: AVSpeechSynthesizer, willSpeakRangeOfSpeechString characterRange: NSRange, utterance: AVSpeechUtterance)
```

## Parameters

- `synthesizer`: The speech synthesizer that’s about to speak an utterance.
- `characterRange`: The range of characters in the utterance’s [`speechString`](../avspeechutterance/speechstring.md) that correspond to the unit of speech the synthesizer is about to speak.
- `utterance`: The utterance that the speech synthesizer is about to speak.

## Discussion

The system calls this method once for each unit of speech in the utterance’s text, which is generally a word.

> **Tip**
>
>  Implement this method if you want to provide a user interface to visually highlight each word as the synthesizer speaks it.

## See Also

### Responding to speech synthesis events

- [`speechSynthesizer(_:didStart:)`](speechsynthesizer(__didstart_)~e3ea96.md) — Tells the delegate when the synthesizer begins speaking an utterance.
- [`speechSynthesizer(_:willSpeak:utterance:)`](speechsynthesizer(__willspeak_utterance_)~070051.md) — Tells the delegate when the synthesizer is about to speak a marker of an utterance’s text.
- [`speechSynthesizer(_:didPause:)`](speechsynthesizer(__didpause_)~737ebf.md) — Tells the delegate when the synthesizer pauses while speaking an utterance.
- [`speechSynthesizer(_:didContinue:)`](speechsynthesizer(__didcontinue_)~4a0140.md) — Tells the delegate when the synthesizer resumes speaking an utterance after pausing.
- [`speechSynthesizer(_:didFinish:)`](speechsynthesizer(__didfinish_)~0d8422.md) — Tells the delegate when the synthesizer finishes speaking an utterance.
- [`speechSynthesizer(_:didCancel:)`](speechsynthesizer(__didcancel_)~5f8b0a.md) — Tells the delegate when the synthesizer cancels speaking an utterance.
