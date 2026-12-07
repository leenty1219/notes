---
title: "write(from:)"
path: /documentation/avfaudio/avaudiofile/write(from:)-4zfhf
url: https://developer.apple.com/documentation/avfaudio/avaudiofile/write(from:)-4zfhf
kind: method
module: AVFAudio
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# write(from:)

*Instance Method*

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
func write(from buffer: AVReadOnlyAudioPCMBuffer) throws
```

## See Also

### Reading and writing audio

- [`read(into:)`](read(into_)~2abec8.md) — Reads an entire audio buffer.
- [`read(into:frameCount:)`](read(into_framecount_)~9822b2.md) — Reads a portion of an audio buffer using the number of frames you specify.
- [`read(frameCount:)`](read(framecount_)~8a3441.md)
- [`write(from:)`](write(from_)-6qgec~37e80a.md) — Writes an audio buffer sequentially.
- [`close()`](close().md) — Closes the audio file.
