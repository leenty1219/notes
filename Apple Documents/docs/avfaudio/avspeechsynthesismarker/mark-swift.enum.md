---
title: "AVSpeechSynthesisMarker.Mark"
path: /documentation/avfaudio/avspeechsynthesismarker/mark-swift.enum
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesismarker/mark-swift.enum
kind: enum
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AVSpeechSynthesisMarker.Mark

*Enumeration*

Constants that describe the type of text.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
enum Mark
```

## Topics

### Creating a mark

- [`init(rawValue:)`](mark-swift.enum/init(rawvalue_)~856649.md)

### Identifying marker types

- [`AVSpeechSynthesisMarker.Mark.word`](mark-swift.enum/word.md) — A type of text that represents a word.
- [`AVSpeechSynthesisMarker.Mark.sentence`](mark-swift.enum/sentence.md) — A type of text that represents a sentence.
- [`AVSpeechSynthesisMarker.Mark.paragraph`](mark-swift.enum/paragraph.md) — A type of text that represents a paragraph.
- [`AVSpeechSynthesisMarker.Mark.phoneme`](mark-swift.enum/phoneme.md) — A type of text that represents a phoneme.
- [`AVSpeechSynthesisMarker.Mark.bookmark`](mark-swift.enum/bookmark.md) — A Speech Synthesis Markup Language (SSML) mark tag.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Inspecting a marker

- [`mark`](mark-swift.property.md) — The type that describes the text.
- [`bookmarkName`](bookmarkname.md) — A string that represents the name of a bookmark.
- [`phoneme`](phoneme.md) — A string that represents a distinct sound.
- [`textRange`](textrange.md) — The location and length of the request’s text.
- [`byteSampleOffset`](bytesampleoffset.md) — The byte offset into the audio buffer.
