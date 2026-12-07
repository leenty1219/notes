---
title: "streamDescription"
path: /documentation/avfaudio/avaudioformat/streamdescription
url: https://developer.apple.com/documentation/avfaudio/avaudioformat/streamdescription
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# streamDescription

*Instance Property*

The audio format properties of a stream of audio data.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var streamDescription: UnsafePointer<AudioStreamBasicDescription> { get }
```

## Discussion

Returns an [`AudioStreamBasicDescription`](../../coreaudiotypes/audiostreambasicdescription.md) that you use with lower-level audio APIs.
