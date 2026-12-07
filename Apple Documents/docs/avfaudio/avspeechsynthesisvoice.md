---
title: "AVSpeechSynthesisVoice"
path: /documentation/avfaudio/avspeechsynthesisvoice
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesisvoice
kind: class
module: AVFAudio
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# AVSpeechSynthesisVoice

*Class*

A distinct voice for use in speech synthesis.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class AVSpeechSynthesisVoice
```

## Overview

The primary factors that distinguish a voice in speech synthesis are language, locale, and quality. Create an instance of `AVSpeechSynthesisVoice` to select a voice that’s appropriate for the text and the language, and set it as the value of the [`voice`](avspeechutterance/voice.md) property on an [`AVSpeechUtterance`](avspeechutterance.md) instance. The voice may optionally reflect a local variant of the language, such as Australian or South African English. For a complete list of supported languages, see [Languages Supported by VoiceOver](https://support.apple.com/en-us/HT206175).

## Topics

### Creating a voice

- [`init(identifier:)`](avspeechsynthesisvoice/init(identifier_)~f2299b.md) — Retrieves a voice for the identifier you specify.
- [`init(language:)`](avspeechsynthesisvoice/init(language_)~0e30ba.md) — Retrieves a voice for the BCP 47 code language code you specify.
- [`speechVoices()`](avspeechsynthesisvoice/speechvoices().md) — Retrieves all available voices on the device.
- [`AVSpeechSynthesisVoiceIdentifierAlex`](avspeechsynthesisvoiceidentifieralex.md) — The voice that the system identifies as Alex.

### Inspecting voices

- [`identifier`](avspeechsynthesisvoice/identifier.md) — The unique identifier of a voice.
- [`name`](avspeechsynthesisvoice/name.md) — The name of a voice.
- [`quality`](avspeechsynthesisvoice/quality.md) — The speech quality of a voice.
- [`gender`](avspeechsynthesisvoice/gender.md) — The gender for a voice.
- [`voiceTraits`](avspeechsynthesisvoice/voicetraits.md) — The traits of a voice.
- [`audioFileSettings`](avspeechsynthesisvoice/audiofilesettings.md) — A dictionary that contains audio file settings.
- [`AVSpeechSynthesisVoiceQuality`](avspeechsynthesisvoicequality.md) — The speech quality of a voice.
- [`AVSpeechSynthesisVoiceGender`](avspeechsynthesisvoicegender.md) — The gender for a voice.
- [`AVSpeechSynthesisVoice.Traits`](avspeechsynthesisvoice/traits.md) — Traits that describe a voice.

### Working with language codes

- [`currentLanguageCode()`](avspeechsynthesisvoice/currentlanguagecode().md) — Returns the language and locale code for the user’s current locale.
- [`language`](avspeechsynthesisvoice/language.md) — A BCP 47 code that contains the voice’s language and locale.

### Initializers

- [`init(coder:)`](avspeechsynthesisvoice/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Spoken text attributes

- [`AVSpeechUtterance`](avspeechutterance.md) — An object that encapsulates the text for speech synthesis and parameters that affect the speech.
