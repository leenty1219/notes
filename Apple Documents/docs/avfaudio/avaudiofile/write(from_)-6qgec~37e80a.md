---
title: "write(from:)"
path: /documentation/avfaudio/avaudiofile/write(from:)-6qgec
url: https://developer.apple.com/documentation/avfaudio/avaudiofile/write(from:)-6qgec
kind: method
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# write(from:)

*Instance Method*

Writes an audio buffer sequentially.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func write(from buffer: AVAudioPCMBuffer) throws
```

## Parameters

- `buffer`: The buffer from which to write to the file. Its format must match the file’s processing format.

## Discussion

The buffer’s [`frameLength`](../avaudiopcmbuffer/framelength.md) signifies how much of the buffer the method writes.

## See Also

### Reading and writing audio

- [`read(into:)`](read(into_)~2abec8.md) — Reads an entire audio buffer.
- [`read(into:frameCount:)`](read(into_framecount_)~9822b2.md) — Reads a portion of an audio buffer using the number of frames you specify.
- [`read(frameCount:)`](read(framecount_)~8a3441.md)
- [`write(from:)`](write(from_)-4zfhf~f47eac.md)
- [`close()`](close().md) — Closes the audio file.
