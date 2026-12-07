---
title: "read(into:)"
path: /documentation/avfaudio/avaudiofile/read(into:)
url: https://developer.apple.com/documentation/avfaudio/avaudiofile/read(into:)
kind: method
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# read(into:)

*Instance Method*

Reads an entire audio buffer.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func read(into buffer: AVAudioPCMBuffer) throws
```

## Parameters

- `buffer`: The buffer from which to read the file. Its format must match the file’s processing format.

## Discussion

When reading sequentially from the [`framePosition`](frameposition.md) property, the method attempts to fill the buffer to its capacity. On return, the buffer’s [`length`](length.md) property indicates the number of sample frames it successfully reads.

## See Also

### Related Documentation

- [`framePosition`](frameposition.md) — The position in the file where the next read or write operation occurs.
- [`length`](length.md) — The number of sample frames in the file.

### Reading and writing audio

- [`read(into:frameCount:)`](read(into_framecount_)~9822b2.md) — Reads a portion of an audio buffer using the number of frames you specify.
- [`read(frameCount:)`](read(framecount_)~8a3441.md)
- [`write(from:)`](write(from_)-6qgec~37e80a.md) — Writes an audio buffer sequentially.
- [`write(from:)`](write(from_)-4zfhf~f47eac.md)
- [`close()`](close().md) — Closes the audio file.
