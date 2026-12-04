---
title: "AVSpeechSynthesizerDelegate"
path: /documentation/avfaudio/avspeechsynthesizerdelegate
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesizerdelegate
kind: protocol
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVSpeechSynthesizerDelegate

*Protocol*

A delegate protocol that contains optional methods you can implement to respond to events that occur during speech synthesis.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
protocol AVSpeechSynthesizerDelegate : NSObjectProtocol, Sendable
```

## Overview

A speech synthesizer sends messages to its delegate for three categories of events:

- The synthesizer starts or finishes speaking an utterance.
- Speech pauses or resumes.
- The synthesizer produces each individual unit of speech, which is generally a word.

## Topics

### Responding to speech synthesis events

- [`speechSynthesizer(_:didStart:)`](avspeechsynthesizerdelegate/speechsynthesizer(__didstart_)~e3ea96.md) — Tells the delegate when the synthesizer begins speaking an utterance.
- [`speechSynthesizer(_:willSpeakRangeOfSpeechString:utterance:)`](avspeechsynthesizerdelegate/speechsynthesizer(__willspeakrangeofspeechstring_utterance_)~f9f5a8.md) — Tells the delegate when the synthesizer is about to speak a portion of an utterance’s text.
- [`speechSynthesizer(_:willSpeak:utterance:)`](avspeechsynthesizerdelegate/speechsynthesizer(__willspeak_utterance_)~070051.md) — Tells the delegate when the synthesizer is about to speak a marker of an utterance’s text.
- [`speechSynthesizer(_:didPause:)`](avspeechsynthesizerdelegate/speechsynthesizer(__didpause_)~737ebf.md) — Tells the delegate when the synthesizer pauses while speaking an utterance.
- [`speechSynthesizer(_:didContinue:)`](avspeechsynthesizerdelegate/speechsynthesizer(__didcontinue_)~4a0140.md) — Tells the delegate when the synthesizer resumes speaking an utterance after pausing.
- [`speechSynthesizer(_:didFinish:)`](avspeechsynthesizerdelegate/speechsynthesizer(__didfinish_)~0d8422.md) — Tells the delegate when the synthesizer finishes speaking an utterance.
- [`speechSynthesizer(_:didCancel:)`](avspeechsynthesizerdelegate/speechsynthesizer(__didcancel_)~5f8b0a.md) — Tells the delegate when the synthesizer cancels speaking an utterance.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Managing the delegate

- [`delegate`](avspeechsynthesizer/delegate.md) — The delegate object for the speech synthesizer.
