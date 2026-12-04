---
title: "close()"
path: /documentation/avfaudio/avaudiofile/close()
url: https://developer.apple.com/documentation/avfaudio/avaudiofile/close()
kind: method
module: AVFAudio
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# close()

*Instance Method*

Closes the audio file.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
func close()
```

## Discussion

Calling this method closes the underlying file, if open. It’s normally unnecessary to close a file opened for reading because it’s automatically closed when released. It’s only necessary to close a file opened for writing in order to achieve specific control over when the file’s header is updated.

> **Note**
>
>  Once closed, further file read or write operations fail with a [`kAudio_FileNotFoundError`](../../coreaudiotypes/kaudio_filenotfounderror.md).

## See Also

### Reading and writing audio

- [`read(into:)`](read(into_)~2abec8.md) — Reads an entire audio buffer.
- [`read(into:frameCount:)`](read(into_framecount_)~9822b2.md) — Reads a portion of an audio buffer using the number of frames you specify.
- [`read(frameCount:)`](read(framecount_)~8a3441.md)
- [`write(from:)`](write(from_)-6qgec~37e80a.md) — Writes an audio buffer sequentially.
- [`write(from:)`](write(from_)-4zfhf~f47eac.md)
