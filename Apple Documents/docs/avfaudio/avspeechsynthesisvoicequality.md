---
title: "AVSpeechSynthesisVoiceQuality"
path: /documentation/avfaudio/avspeechsynthesisvoicequality
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesisvoicequality
kind: enum
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# AVSpeechSynthesisVoiceQuality

*Enumeration*

The speech quality of a voice.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum AVSpeechSynthesisVoiceQuality
```

## Topics

### Creating a voice quality

- [`init(rawValue:)`](avspeechsynthesisvoicequality/init(rawvalue_)~856649.md)

### Identifying voice qualities

- [`AVSpeechSynthesisVoiceQuality.default`](avspeechsynthesisvoicequality/default.md) — A basic quality voice that’s  available on the device by default.
- [`AVSpeechSynthesisVoiceQuality.enhanced`](avspeechsynthesisvoicequality/enhanced.md) — An enhanced quality voice that you must download to use.
- [`AVSpeechSynthesisVoiceQuality.premium`](avspeechsynthesisvoicequality/premium.md) — A premium quality voice that you must download to use.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Inspecting voices

- [`identifier`](avspeechsynthesisvoice/identifier.md) — The unique identifier of a voice.
- [`name`](avspeechsynthesisvoice/name.md) — The name of a voice.
- [`quality`](avspeechsynthesisvoice/quality.md) — The speech quality of a voice.
- [`gender`](avspeechsynthesisvoice/gender.md) — The gender for a voice.
- [`voiceTraits`](avspeechsynthesisvoice/voicetraits.md) — The traits of a voice.
- [`audioFileSettings`](avspeechsynthesisvoice/audiofilesettings.md) — A dictionary that contains audio file settings.
- [`AVSpeechSynthesisVoiceGender`](avspeechsynthesisvoicegender.md) — The gender for a voice.
- [`AVSpeechSynthesisVoice.Traits`](avspeechsynthesisvoice/traits.md) — Traits that describe a voice.
