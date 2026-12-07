---
title: "isOpen"
path: /documentation/avfaudio/avaudiofile/isopen
url: https://developer.apple.com/documentation/avfaudio/avaudiofile/isopen
kind: property
module: AVFAudio
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# isOpen

*Instance Property*

A Boolean value that indicates whether the file is open.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
var isOpen: Bool { get }
```

## See Also

### Getting audio file properties

- [`url`](url.md) — The location of the audio file.
- [`fileFormat`](fileformat.md) — The on-disk format of the file.
- [`processingFormat`](processingformat.md) — The processing format of the file.
- [`length`](length.md) — The number of sample frames in the file.
- [`AVAudioFramePosition`](../avaudioframeposition.md) — A position in an audio file or stream.
- [`framePosition`](frameposition.md) — The position in the file where the next read or write operation occurs.
- [`AVAudioFrameCount`](../avaudioframecount.md) — A number of audio sample frames.
- [`AVAudioFileTypeKey`](../avaudiofiletypekey.md) — A string that indicates the audio file type.
