---
title: "AVSpeechBoundary"
path: /documentation/avfaudio/avspeechboundary
url: https://developer.apple.com/documentation/avfaudio/avspeechboundary
kind: enum
module: AVFAudio
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# AVSpeechBoundary

*Enumeration*

Specifies when to pause or stop speech.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
enum AVSpeechBoundary
```

## Topics

### Creating a speech boundary

- [`init(rawValue:)`](avspeechboundary/init(rawvalue_)~856649.md)

### Choosing a speech boundary

- [`AVSpeechBoundary.immediate`](avspeechboundary/immediate.md) — Indicates to pause or stop speech immediately.
- [`AVSpeechBoundary.word`](avspeechboundary/word.md) — Indicates to pause or stop speech after the synthesizer finishes speaking the current word.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Controlling speech

- [`speak(_:)`](avspeechsynthesizer/speak(__)~01bb94.md) — Adds the utterance you specify to the speech synthesizer’s queue.
- [`continueSpeaking()`](avspeechsynthesizer/continuespeaking().md) — Resumes speech from its paused point.
- [`pauseSpeaking(at:)`](avspeechsynthesizer/pausespeaking(at_)~74e347.md) — Pauses speech at the boundary you specify.
- [`stopSpeaking(at:)`](avspeechsynthesizer/stopspeaking(at_)~10ad59.md) — Stops speech at the boundary you specify.
