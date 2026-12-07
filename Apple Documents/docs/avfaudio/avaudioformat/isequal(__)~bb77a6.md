---
title: "isEqual(_:)"
path: /documentation/avfaudio/avaudioformat/isequal(_:)
url: https://developer.apple.com/documentation/avfaudio/avaudioformat/isequal(_:)
kind: method
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isEqual(_:)

*Instance Method*

Indicates whether the audio format instance and a specified object are functionally equivalent.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func isEqual(_ object: Any) -> Bool
```

## Parameters

- `object`: The object to compare.

## Return Value

A Boolean value of [`true`](../../swift/true.md) if the receiver and `object` are equal; otherwise, [`false`](../../swift/false.md).

## Discussion

The PCM format ignores interleaveness for mono.

The method ignores the differences in the [`AudioStreamBasicDescription`](../../coreaudiotypes/audiostreambasicdescription.md) alignment and packedness when they’re not significant. For example, with one channel, 2 bytes per frame, 16 bits per channel, and neither alignment, the format is implicit packedness and the method can interpret it as either high- or low-aligned.

For [`AVAudioChannelLayout`](../avaudiochannellayout.md), the method considers a layout with the standard mono or stereo tag to be equivalent to a `nil` layout.

Otherwise, the method compares the layouts for equality.
