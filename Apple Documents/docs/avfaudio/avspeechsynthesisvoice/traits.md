---
title: "AVSpeechSynthesisVoice.Traits"
path: /documentation/avfaudio/avspeechsynthesisvoice/traits
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesisvoice/traits
kind: struct
module: AVFAudio
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# AVSpeechSynthesisVoice.Traits

*Structure*

Traits that describe a voice.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
struct Traits
```

## Topics

### Creating a voice trait

- [`init(rawValue:)`](traits/init(rawvalue_)~856649.md) — Creates a voice trait with the corresponding integer that you specify.

### Inspecting a voice trait

- [`isNoveltyVoice`](traits/isnoveltyvoice.md) — The trait that indicates a voice is a novelty voice.
- [`isPersonalVoice`](traits/ispersonalvoice.md) — The trait that indicates a voice is a personal voice.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Inspecting voices

- [`identifier`](identifier.md) — The unique identifier of a voice.
- [`name`](name.md) — The name of a voice.
- [`quality`](quality.md) — The speech quality of a voice.
- [`gender`](gender.md) — The gender for a voice.
- [`voiceTraits`](voicetraits.md) — The traits of a voice.
- [`audioFileSettings`](audiofilesettings.md) — A dictionary that contains audio file settings.
- [`AVSpeechSynthesisVoiceQuality`](../avspeechsynthesisvoicequality.md) — The speech quality of a voice.
- [`AVSpeechSynthesisVoiceGender`](../avspeechsynthesisvoicegender.md) — The gender for a voice.
