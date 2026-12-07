---
title: "presentationLatency"
path: /documentation/avfaudio/avaudioionode/presentationlatency
url: https://developer.apple.com/documentation/avfaudio/avaudioionode/presentationlatency
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# presentationLatency

*Instance Property*

The presentation or hardware latency, applicable when rendering to or from an audio device.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var presentationLatency: TimeInterval { get }
```

## Discussion

This corresponds to `kAudioDevicePropertyLatency` and `kAudioStreamPropertyLatency`. For more information, see `AudioHardwareBase.h` in `CoreAudio.Framework`.
