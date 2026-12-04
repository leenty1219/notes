---
title: "AVSpeechSynthesisProviderVoice"
path: /documentation/avfaudio/avspeechsynthesisprovidervoice
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesisprovidervoice
kind: class
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AVSpeechSynthesisProviderVoice

*Class*

An object that represents a voice that an audio unit provides to its host.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
class AVSpeechSynthesisProviderVoice
```

## Overview

This is a voice that an [`AVSpeechSynthesisProviderAudioUnit`](avspeechsynthesisprovideraudiounit.md) provides to the system, distinct from [`AVSpeechSynthesisVoice`](avspeechsynthesisvoice.md). Use [`speechVoices`](avspeechsynthesisprovideraudiounit/speechvoices.md) to access the underlying [`AVSpeechSynthesisVoice`](avspeechsynthesisvoice.md) in the voice quality [`AVSpeechSynthesisVoiceQuality.enhanced`](avspeechsynthesisvoicequality/enhanced.md).

## Topics

### Creating a voice

- [`init(name:identifier:primaryLanguages:supportedLanguages:)`](avspeechsynthesisprovidervoice/init(name_identifier_primarylanguages_supportedlanguages_)~5a460d.md) — Creates a voice with a name, an identifier, and language information.

### Inspecting a voice

- [`age`](avspeechsynthesisprovidervoice/age.md) — The age of the voice, in years.
- [`gender`](avspeechsynthesisprovidervoice/gender.md) — The gender of the voice.
- [`AVSpeechSynthesisVoiceGender`](avspeechsynthesisvoicegender.md) — The gender for a voice.
- [`identifier`](avspeechsynthesisprovidervoice/identifier.md) — The unique identifier for the voice.
- [`name`](avspeechsynthesisprovidervoice/name.md) — The localized name of the voice.
- [`primaryLanguages`](avspeechsynthesisprovidervoice/primarylanguages.md) — A list of BCP 47 codes that identify the languages the synthesizer uses.
- [`supportedLanguages`](avspeechsynthesisprovidervoice/supportedlanguages.md) — A list of BCP 47 codes that identify the languages a voice supports.
- [`version`](avspeechsynthesisprovidervoice/version.md) — The version of the voice.
- [`voiceSize`](avspeechsynthesisprovidervoice/voicesize.md) — The size of the voice package on disk, in bytes.

### Updating a voice

- [`updateSpeechVoices()`](avspeechsynthesisprovidervoice/updatespeechvoices().md) — Updates the voices your app provides to the system.

### Initializers

- [`init(coder:)`](avspeechsynthesisprovidervoice/init(coder_)~4dd5ba.md)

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
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting and setting voices

- [`speechVoices`](avspeechsynthesisprovideraudiounit/speechvoices.md) — A list of voices the audio unit provides to the system.
