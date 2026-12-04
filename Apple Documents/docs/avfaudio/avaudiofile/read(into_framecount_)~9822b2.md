---
title: "read(into:frameCount:)"
path: /documentation/avfaudio/avaudiofile/read(into:framecount:)
url: https://developer.apple.com/documentation/avfaudio/avaudiofile/read(into:framecount:)
kind: method
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# read(into:frameCount:)

*Instance Method*

Reads a portion of an audio buffer using the number of frames you specify.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func read(into buffer: AVAudioPCMBuffer, frameCount frames: AVAudioFrameCount) throws
```

## Parameters

- `buffer`: The buffer from which to read the file. Its format must match the file’s processing format.
- `frames`: The number of frames to read.

## Discussion

You use this method to read fewer frames than the buffer’s `frameCapacity`.

## See Also

### Reading and writing audio

- [`read(into:)`](read(into_)~2abec8.md) — Reads an entire audio buffer.
- [`read(frameCount:)`](read(framecount_)~8a3441.md)
- [`write(from:)`](write(from_)-6qgec~37e80a.md) — Writes an audio buffer sequentially.
- [`write(from:)`](write(from_)-4zfhf~f47eac.md)
- [`close()`](close().md) — Closes the audio file.
