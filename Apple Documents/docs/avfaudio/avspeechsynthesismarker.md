---
title: "AVSpeechSynthesisMarker"
path: /documentation/avfaudio/avspeechsynthesismarker
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesismarker
kind: class
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AVSpeechSynthesisMarker

*Class*

An object that contains information about the synthesized audio.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
class AVSpeechSynthesisMarker
```

## Topics

### Creating a marker

- [`init(markerType:forTextRange:atByteSampleOffset:)`](avspeechsynthesismarker/init(markertype_fortextrange_atbytesampleoffset_)~0cae52.md) — Creates a marker with a type and location of the request’s text.
- [`init(wordRange:atByteSampleOffset:)`](avspeechsynthesismarker/init(wordrange_atbytesampleoffset_)~70b413.md) — Creates a word marker with a range of the word and offset into the audio buffer.
- [`init(sentenceRange:atByteSampleOffset:)`](avspeechsynthesismarker/init(sentencerange_atbytesampleoffset_)~352c73.md) — Creates a sentence marker with a range of the sentence and offset into the audio buffer.
- [`init(paragraphRange:atByteSampleOffset:)`](avspeechsynthesismarker/init(paragraphrange_atbytesampleoffset_)~4ddf23.md) — Creates a paragraph marker with a range of the paragraph and offset into the audio buffer.
- [`init(phonemeString:atByteSampleOffset:)`](avspeechsynthesismarker/init(phonemestring_atbytesampleoffset_)~1d76f6.md) — Creates a phoneme marker with a range of the phoneme and offset into the audio buffer.
- [`init(bookmarkName:atByteSampleOffset:)`](avspeechsynthesismarker/init(bookmarkname_atbytesampleoffset_)~bfc63e.md) — Creates a bookmark marker with a name and offset into the audio buffer.

### Inspecting a marker

- [`mark`](avspeechsynthesismarker/mark-swift.property.md) — The type that describes the text.
- [`bookmarkName`](avspeechsynthesismarker/bookmarkname.md) — A string that represents the name of a bookmark.
- [`phoneme`](avspeechsynthesismarker/phoneme.md) — A string that represents a distinct sound.
- [`textRange`](avspeechsynthesismarker/textrange.md) — The location and length of the request’s text.
- [`byteSampleOffset`](avspeechsynthesismarker/bytesampleoffset.md) — The byte offset into the audio buffer.
- [`AVSpeechSynthesisMarker.Mark`](avspeechsynthesismarker/mark-swift.enum.md) — Constants that describe the type of text.

### Initializers

- [`init(coder:)`](avspeechsynthesismarker/init(coder_)~4dd5ba.md)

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

### Directing speech output

- [`usesApplicationAudioSession`](avspeechsynthesizer/usesapplicationaudiosession.md) — A Boolean value that specifies whether the app manages the audio session.
- [`mixToTelephonyUplink`](avspeechsynthesizer/mixtotelephonyuplink.md) — A Boolean value that specifies whether to send synthesized speech to an active call.
- [`outputChannels`](avspeechsynthesizer/outputchannels.md) — An array of audio session channels to route generated speech.
- [`write(_:toBufferCallback:)`](avspeechsynthesizer/write(__tobuffercallback_)~578102.md) — Generates speech for the utterance and invokes the callback with the audio buffer.
- [`AVSpeechSynthesizer.BufferCallback`](avspeechsynthesizer/buffercallback.md) — A type that defines a callback that receives a buffer of generated speech.
- [`write(_:toBufferCallback:toMarkerCallback:)`](avspeechsynthesizer/write(__tobuffercallback_tomarkercallback_)~067406.md) — Generates audio buffers and associated metadata for storage or further speech synthesis processing.
- [`AVSpeechSynthesizer.MarkerCallback`](avspeechsynthesizer/markercallback.md) — A type that defines a callback that receives speech markers.
