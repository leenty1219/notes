---
title: "framePosition"
path: /documentation/avfaudio/avaudiofile/frameposition
url: https://developer.apple.com/documentation/avfaudio/avaudiofile/frameposition
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# framePosition

*Instance Property*

The position in the file where the next read or write operation occurs.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var framePosition: AVAudioFramePosition { get set }
```

## Discussion

Set the `framePosition` property to perform a seek before a read or write. A read or write operation advances the frame position value by the number of frames it reads or writes.

## See Also

### Getting audio file properties

- [`url`](url.md) — The location of the audio file.
- [`fileFormat`](fileformat.md) — The on-disk format of the file.
- [`processingFormat`](processingformat.md) — The processing format of the file.
- [`length`](length.md) — The number of sample frames in the file.
- [`AVAudioFramePosition`](../avaudioframeposition.md) — A position in an audio file or stream.
- [`AVAudioFrameCount`](../avaudioframecount.md) — A number of audio sample frames.
- [`AVAudioFileTypeKey`](../avaudiofiletypekey.md) — A string that indicates the audio file type.
- [`isOpen`](isopen.md) — A Boolean value that indicates whether the file is open.
