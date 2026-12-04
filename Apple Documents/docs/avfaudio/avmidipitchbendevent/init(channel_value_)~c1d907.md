---
title: "init(channel:value:)"
path: /documentation/avfaudio/avmidipitchbendevent/init(channel:value:)
url: https://developer.apple.com/documentation/avfaudio/avmidipitchbendevent/init(channel:value:)
kind: init
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# init(channel:value:)

*Initializer*

Creates an event with a channel and pitch bend value.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
init(channel: UInt32, value: UInt32)
```

## Parameters

- `channel`: The MIDI channel for the message, between `0` and `15`.
- `value`: The pitch bend value, between `0` and `16383`.
