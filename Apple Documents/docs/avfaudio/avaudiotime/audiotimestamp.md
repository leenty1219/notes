---
title: "audioTimeStamp"
path: /documentation/avfaudio/avaudiotime/audiotimestamp
url: https://developer.apple.com/documentation/avfaudio/avaudiotime/audiotimestamp
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# audioTimeStamp

*Instance Property*

The time as an audio timestamp.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var audioTimeStamp: AudioTimeStamp { get }
```

## Discussion

This is useful for compatibility with lower-level Core Audio and Audio Toolbox API.
