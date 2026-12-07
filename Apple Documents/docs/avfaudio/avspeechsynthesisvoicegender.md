---
title: "AVSpeechSynthesisVoiceGender"
path: /documentation/avfaudio/avspeechsynthesisvoicegender
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesisvoicegender
kind: enum
module: AVFAudio
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# AVSpeechSynthesisVoiceGender

*Enumeration*

The gender for a voice.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
enum AVSpeechSynthesisVoiceGender
```

## Topics

### Creating a voice gender

- [`init(rawValue:)`](avspeechsynthesisvoicegender/init(rawvalue_)~856649.md)

### Identifying voice genders

- [`AVSpeechSynthesisVoiceGender.unspecified`](avspeechsynthesisvoicegender/unspecified.md) — The nonspecific gender option.
- [`AVSpeechSynthesisVoiceGender.male`](avspeechsynthesisvoicegender/male.md) — The male voice option.
- [`AVSpeechSynthesisVoiceGender.female`](avspeechsynthesisvoicegender/female.md) — The female voice option.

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
- [`AVSpeechSynthesisVoiceQuality`](avspeechsynthesisvoicequality.md) — The speech quality of a voice.
- [`AVSpeechSynthesisVoice.Traits`](avspeechsynthesisvoice/traits.md) — Traits that describe a voice.
