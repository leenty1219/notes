---
title: "textRange"
path: /documentation/avfaudio/avspeechsynthesismarker/textrange
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesismarker/textrange
kind: property
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# textRange

*Instance Property*

The location and length of the request’s text.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
var textRange: NSRange { get set }
```

## See Also

### Inspecting a marker

- [`mark`](mark-swift.property.md) — The type that describes the text.
- [`bookmarkName`](bookmarkname.md) — A string that represents the name of a bookmark.
- [`phoneme`](phoneme.md) — A string that represents a distinct sound.
- [`byteSampleOffset`](bytesampleoffset.md) — The byte offset into the audio buffer.
- [`AVSpeechSynthesisMarker.Mark`](mark-swift.enum.md) — Constants that describe the type of text.
