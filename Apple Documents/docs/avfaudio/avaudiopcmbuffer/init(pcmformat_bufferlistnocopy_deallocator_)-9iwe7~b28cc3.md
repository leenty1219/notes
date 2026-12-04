---
title: "init(pcmFormat:bufferListNoCopy:deallocator:)"
path: /documentation/avfaudio/avaudiopcmbuffer/init(pcmformat:bufferlistnocopy:deallocator:)-9iwe7
url: https://developer.apple.com/documentation/avfaudio/avaudiopcmbuffer/init(pcmformat:bufferlistnocopy:deallocator:)-9iwe7
kind: init
module: AVFAudio
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(pcmFormat:bufferListNoCopy:deallocator:)

*Initializer*

Creates a PCM audio buffer instance without copying samples, for PCM audio data, with a specified buffer list and a deallocator closure.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
init?(pcmFormat format: AVAudioFormat, bufferListNoCopy bufferList: UnsafePointer<AudioBufferList>, deallocator: ((UnsafePointer<AudioBufferList>) -> Void)? = nil)
```

## Parameters

- `format`: The format of the PCM audio the buffer contains.
- `bufferList`: The buffer list with the memory to contain the PCM audio data.
- `deallocator`: The closure the method invokes when the resulting PCM buffer object deallocates.

## Return Value

A new [`AVAudioPCMBuffer`](../avaudiopcmbuffer.md) instance, or `nil` if it’s not possible.

## Discussion

Use the deallocator parameter to define your own deallocation behavior for the audio buffer list’s underlying memory. The buffer list sent to the deallocator is identical to the one you specify, in term of buffer count and each buffer’s [`mData`](../../coreaudiotypes/audiobuffer/mdata.md) and [`mDataByteSize`](../../coreaudiotypes/audiobuffer/mdatabytesize.md) members.

The method returns `nil` due to the following reasons:

- The format has zero bytes per frame.
- The buffer you specify has zero number of buffers.
- The buffer list’s pointer to the buffer of audio data is in a `nil` state.
- Each of the buffer’s data byte size aren’t equal, or if any of the buffers’ data byte size is zero.
- There’s a mismatch between the format’s number of buffers and the buffer list’s size (1 if interleaved, [`mChannelsPerFrame`](../../coreaudiotypes/audiostreambasicdescription/mchannelsperframe.md) if deinterleaved).

## See Also

### Creating a PCM audio buffer

- [`init(pcmFormat:frameCapacity:)`](init(pcmformat_framecapacity_)-5jhd5~d38e29.md) — Creates a PCM audio buffer instance for PCM audio data.
- [`init(copying:)`](init(copying_)-68es5~389a95.md) — Creates a mutable buffer by copying another PCM buffer’s audio data.
- [`init(copying:)`](init(copying_)-875xm~a1a32e.md) — Creates a mutable buffer by copying a read-only buffer’s audio data.
