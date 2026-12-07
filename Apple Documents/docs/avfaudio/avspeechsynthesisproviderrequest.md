---
title: "AVSpeechSynthesisProviderRequest"
path: /documentation/avfaudio/avspeechsynthesisproviderrequest
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesisproviderrequest
kind: class
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AVSpeechSynthesisProviderRequest

*Class*

An object that represents the text to synthesize and the voice to use.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
class AVSpeechSynthesisProviderRequest
```

## Topics

### Creating a request

- [`init(ssmlRepresentation:voice:)`](avspeechsynthesisproviderrequest/init(ssmlrepresentation_voice_)-7elh~ba00f0.md) — Creates a request with a voice and a description.

### Inspecting a request

- [`ssmlRepresentation`](avspeechsynthesisproviderrequest/ssmlrepresentation.md) — The description of the text to synthesize.
- [`voice`](avspeechsynthesisproviderrequest/voice.md) — The voice to use in the speech request.
- [`AVSpeechSynthesisProviderVoice`](avspeechsynthesisprovidervoice.md) — An object that represents a voice that an audio unit provides to its host.

### Initializers

- [`init(SSMLRepresentation:voice:)`](avspeechsynthesisproviderrequest/init(ssmlrepresentation_voice_)-5v77t~c846a5.md)
- [`init(coder:)`](avspeechsynthesisproviderrequest/init(coder_)~4dd5ba.md)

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

### Rendering speech

- [`synthesizeSpeechRequest(_:)`](avspeechsynthesisprovideraudiounit/synthesizespeechrequest(__)~8da49e.md) — Sets the text to synthesize and the voice to use.
