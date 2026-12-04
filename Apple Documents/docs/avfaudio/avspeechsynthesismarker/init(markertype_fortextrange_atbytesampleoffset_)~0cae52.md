---
title: "init(markerType:forTextRange:atByteSampleOffset:)"
path: /documentation/avfaudio/avspeechsynthesismarker/init(markertype:fortextrange:atbytesampleoffset:)
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesismarker/init(markertype:fortextrange:atbytesampleoffset:)
kind: init
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(markerType:forTextRange:atByteSampleOffset:)

*Initializer*

Creates a marker with a type and location of the request’s text.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
init(markerType type: AVSpeechSynthesisMarker.Mark, forTextRange range: NSRange, atByteSampleOffset byteSampleOffset: Int)
```

## Parameters

- `type`: The type that describes the text.
- `range`: The location and length of the request’s text.
- `byteSampleOffset`: The byte offset into the audio buffer.

## See Also

### Creating a marker

- [`init(wordRange:atByteSampleOffset:)`](init(wordrange_atbytesampleoffset_)~70b413.md) — Creates a word marker with a range of the word and offset into the audio buffer.
- [`init(sentenceRange:atByteSampleOffset:)`](init(sentencerange_atbytesampleoffset_)~352c73.md) — Creates a sentence marker with a range of the sentence and offset into the audio buffer.
- [`init(paragraphRange:atByteSampleOffset:)`](init(paragraphrange_atbytesampleoffset_)~4ddf23.md) — Creates a paragraph marker with a range of the paragraph and offset into the audio buffer.
- [`init(phonemeString:atByteSampleOffset:)`](init(phonemestring_atbytesampleoffset_)~1d76f6.md) — Creates a phoneme marker with a range of the phoneme and offset into the audio buffer.
- [`init(bookmarkName:atByteSampleOffset:)`](init(bookmarkname_atbytesampleoffset_)~bfc63e.md) — Creates a bookmark marker with a name and offset into the audio buffer.
