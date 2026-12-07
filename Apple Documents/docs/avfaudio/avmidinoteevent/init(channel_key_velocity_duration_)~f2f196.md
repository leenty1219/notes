---
title: "init(channel:key:velocity:duration:)"
path: /documentation/avfaudio/avmidinoteevent/init(channel:key:velocity:duration:)
url: https://developer.apple.com/documentation/avfaudio/avmidinoteevent/init(channel:key:velocity:duration:)
kind: init
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# init(channel:key:velocity:duration:)

*Initializer*

Creates an event with a MIDI channel, key number, velocity, and duration.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
init(channel: UInt32, key keyNum: UInt32, velocity: UInt32, duration: AVMusicTimeStamp)
```

## Parameters

- `channel`: The MIDI channel, between `0` and `15`.
- `keyNum`: The MIDI key number, between `0` and `127`.
- `velocity`: The MIDI velocity, between `0` and `127`.
- `duration`: The duration for this note, in beats.
