---
title: "init()"
path: /documentation/avfaudio/avaudioengine/init()
url: https://developer.apple.com/documentation/avfaudio/avaudioengine/init()
kind: init
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init()

*Initializer*

Creates an audio engine instance for rendering in real time.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init()
```

## Return Value

A new `AVAudioEngine` instance.

## Discussion

To operate in manual rendering mode, which removes real-time running constraints, see [`enableManualRenderingMode(_:format:maximumFrameCount:)`](enablemanualrenderingmode(__format_maximumframecount_)~b9631f.md).
