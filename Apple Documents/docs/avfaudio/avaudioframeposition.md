---
title: "AVAudioFramePosition"
path: /documentation/avfaudio/avaudioframeposition
url: https://developer.apple.com/documentation/avfaudio/avaudioframeposition
kind: typealias
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVAudioFramePosition

*Type Alias*

A position in an audio file or stream.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias AVAudioFramePosition = Int64
```

## See Also

### Getting audio file properties

- [`url`](avaudiofile/url.md) — The location of the audio file.
- [`fileFormat`](avaudiofile/fileformat.md) — The on-disk format of the file.
- [`processingFormat`](avaudiofile/processingformat.md) — The processing format of the file.
- [`length`](avaudiofile/length.md) — The number of sample frames in the file.
- [`framePosition`](avaudiofile/frameposition.md) — The position in the file where the next read or write operation occurs.
- [`AVAudioFrameCount`](avaudioframecount.md) — A number of audio sample frames.
- [`AVAudioFileTypeKey`](avaudiofiletypekey.md) — A string that indicates the audio file type.
- [`isOpen`](avaudiofile/isopen.md) — A Boolean value that indicates whether the file is open.
