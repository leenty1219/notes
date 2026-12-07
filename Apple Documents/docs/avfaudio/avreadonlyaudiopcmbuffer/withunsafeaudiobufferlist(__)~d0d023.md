---
title: "withUnsafeAudioBufferList(_:)"
path: /documentation/avfaudio/avreadonlyaudiopcmbuffer/withunsafeaudiobufferlist(_:)
url: https://developer.apple.com/documentation/avfaudio/avreadonlyaudiopcmbuffer/withunsafeaudiobufferlist(_:)
kind: method
module: AVFAudio
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# withUnsafeAudioBufferList(_:)

*Instance Method*

Provides scoped read-only access to the audio buffer list.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
func withUnsafeAudioBufferList<R>(_ body: (UnsafePointer<AudioBufferList>) throws -> R) rethrows -> R
```

## Parameters

- `body`: A closure that receives a pointer to the audio buffer list.

## Return Value

The value returned by the closure.

## Discussion

> **Warning**
>
> Although the `AudioBufferList` pointer is const, each `AudioBuffer` within the list exposes `mData` as `UnsafeMutableRawPointer`. You must not modify the buffer data through these pointers. Doing so results in undefined behavior and violates the read-only contract of this type.

## See Also

### Accessing channel data

- [`channelData(_:)`](channeldata(__)~54af23.md) — Returns read-only access to a specific channel’s data.
- [`AVReadOnlyAudioPCMBuffer.ChannelData`](channeldata.md) — Represents read-only channel data.
