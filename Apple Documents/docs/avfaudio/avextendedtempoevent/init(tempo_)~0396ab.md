---
title: "init(tempo:)"
path: /documentation/avfaudio/avextendedtempoevent/init(tempo:)
url: https://developer.apple.com/documentation/avfaudio/avextendedtempoevent/init(tempo:)
kind: init
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# init(tempo:)

*Initializer*

Creates an extended tempo event.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
init(tempo: Double)
```

## Parameters

- `tempo`: The tempo in beats per minute as a positive value.

## Discussion

The new tempo begins at the timestamp for this event.
