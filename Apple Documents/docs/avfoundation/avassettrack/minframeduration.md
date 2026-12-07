---
title: "minFrameDuration"
path: /documentation/avfoundation/avassettrack/minframeduration
url: https://developer.apple.com/documentation/avfoundation/avassettrack/minframeduration
kind: property
module: AVFoundation
platforms: "iOS 7.0+ (deprecated 16.0), iPadOS 7.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.10+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), watchOS 1.0+ (deprecated 9.0)"
---

# minFrameDuration

*Instance Property*

The minimum duration of the track’s frames.

**Availability:** iOS 7.0+ (deprecated 16.0), iPadOS 7.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.10+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), watchOS 1.0+ (deprecated 9.0)

```swift
var minFrameDuration: CMTime { get }
```

## Discussion

A track’s minimum frame duration is the reciprocal of its maximum frame rate. For example, a video track with a maximum frame rate of 30 frames per second has a minimum frame duration of 1/30, or 0.033 seconds.

The value of this property is [`invalid`](../../coremedia/cmtime/invalid.md) if the track can’t calculate its minimum frame duration, or if it’s unknown.
