---
title: "init(channel:messageType:value:)"
path: /documentation/avfaudio/avmidicontrolchangeevent/init(channel:messagetype:value:)
url: https://developer.apple.com/documentation/avfaudio/avmidicontrolchangeevent/init(channel:messagetype:value:)
kind: init
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# init(channel:messageType:value:)

*Initializer*

Creates an event with a channel, control change type, and a value.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
init(channel: UInt32, messageType: AVMIDIControlChangeEvent.MessageType, value: UInt32)
```

## Parameters

- `channel`: The MIDI channel for the control change, between `0` and `15`.
- `messageType`: The type that indicates which MIDI control change message to send.
- `value`: The value for the control change.
