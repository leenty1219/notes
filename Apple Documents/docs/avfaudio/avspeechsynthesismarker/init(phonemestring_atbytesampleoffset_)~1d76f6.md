---
title: "init(phonemeString:atByteSampleOffset:)"
path: /documentation/avfaudio/avspeechsynthesismarker/init(phonemestring:atbytesampleoffset:)
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesismarker/init(phonemestring:atbytesampleoffset:)
kind: init
module: AVFAudio
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# init(phonemeString:atByteSampleOffset:)

*Initializer*

Creates a phoneme marker with a range of the phoneme and offset into the audio buffer.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
init(phonemeString phoneme: String, atByteSampleOffset byteSampleOffset: Int)
```

## Parameters

- `phoneme`: A string that represents a distinct sound.
- `byteSampleOffset`: The byte offset into the audio buffer.

## See Also

### Creating a marker

- [`init(markerType:forTextRange:atByteSampleOffset:)`](init(markertype_fortextrange_atbytesampleoffset_)~0cae52.md) — Creates a marker with a type and location of the request’s text.
- [`init(wordRange:atByteSampleOffset:)`](init(wordrange_atbytesampleoffset_)~70b413.md) — Creates a word marker with a range of the word and offset into the audio buffer.
- [`init(sentenceRange:atByteSampleOffset:)`](init(sentencerange_atbytesampleoffset_)~352c73.md) — Creates a sentence marker with a range of the sentence and offset into the audio buffer.
- [`init(paragraphRange:atByteSampleOffset:)`](init(paragraphrange_atbytesampleoffset_)~4ddf23.md) — Creates a paragraph marker with a range of the paragraph and offset into the audio buffer.
- [`init(bookmarkName:atByteSampleOffset:)`](init(bookmarkname_atbytesampleoffset_)~bfc63e.md) — Creates a bookmark marker with a name and offset into the audio buffer.
