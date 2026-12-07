---
title: "init(copying:)"
path: /documentation/avfaudio/avaudiopcmbuffer/init(copying:)-875xm
url: https://developer.apple.com/documentation/avfaudio/avaudiopcmbuffer/init(copying:)-875xm
kind: init
module: AVFAudio
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# init(copying:)

*Initializer*

Creates a mutable buffer by copying a read-only buffer’s audio data.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
convenience init(copying readOnlyBuffer: AVReadOnlyAudioPCMBuffer)
```

## Parameters

- `readOnlyBuffer`: The read-only buffer to copy from.

## Discussion

This initializer allocates a new mutable buffer and copies all audio data from the read-only buffer.

## See Also

### Creating a PCM audio buffer

- [`init(pcmFormat:frameCapacity:)`](init(pcmformat_framecapacity_)-5jhd5~d38e29.md) — Creates a PCM audio buffer instance for PCM audio data.
- [`init(pcmFormat:bufferListNoCopy:deallocator:)`](init(pcmformat_bufferlistnocopy_deallocator_)-9iwe7~b28cc3.md) — Creates a PCM audio buffer instance without copying samples, for PCM audio data, with a specified buffer list and a deallocator closure.
- [`init(copying:)`](init(copying_)-68es5~389a95.md) — Creates a mutable buffer by copying another PCM buffer’s audio data.
