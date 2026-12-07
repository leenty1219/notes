---
title: "init(pcmFormat:frameCapacity:)"
path: /documentation/avfaudio/avaudiopcmbuffer/init(pcmformat:framecapacity:)-5jhd5
url: https://developer.apple.com/documentation/avfaudio/avaudiopcmbuffer/init(pcmformat:framecapacity:)-5jhd5
kind: init
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(pcmFormat:frameCapacity:)

*Initializer*

Creates a PCM audio buffer instance for PCM audio data.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init?(pcmFormat format: AVAudioFormat, frameCapacity: AVAudioFrameCount)
```

## Parameters

- `format`: The format of the PCM audio the buffer contains.
- `frameCapacity`: The capacity of the buffer in PCM sample frames.

## Return Value

A new [`AVAudioPCMBuffer`](../avaudiopcmbuffer.md) instance, or `nil` if it’s not possible.

## Discussion

The method returns `nil` due to the following reasons:

- The format has zero bytes per frame.
- The system can’t represent the buffer byte capacity as an unsigned 32-bit integer.

## See Also

### Related Documentation

- [`frameLength`](framelength.md) — The current number of valid sample frames in the buffer.
- [`frameCapacity`](framecapacity.md) — The buffer’s capacity, in audio sample frames.

### Creating a PCM audio buffer

- [`init(pcmFormat:bufferListNoCopy:deallocator:)`](init(pcmformat_bufferlistnocopy_deallocator_)-9iwe7~b28cc3.md) — Creates a PCM audio buffer instance without copying samples, for PCM audio data, with a specified buffer list and a deallocator closure.
- [`init(copying:)`](init(copying_)-68es5~389a95.md) — Creates a mutable buffer by copying another PCM buffer’s audio data.
- [`init(copying:)`](init(copying_)-875xm~a1a32e.md) — Creates a mutable buffer by copying a read-only buffer’s audio data.
