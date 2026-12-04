---
title: "init(channel:programNumber:)"
path: /documentation/avfaudio/avmidiprogramchangeevent/init(channel:programnumber:)
url: https://developer.apple.com/documentation/avfaudio/avmidiprogramchangeevent/init(channel:programnumber:)
kind: init
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# init(channel:programNumber:)

*Initializer*

Creates a program change event with a channel and program number.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
init(channel: UInt32, programNumber: UInt32)
```

## Parameters

- `channel`: The MIDI channel for the message, between `0` and `15`.
- `programNumber`: The program number to send, between `0` and `127`.

## Discussion

The instrument this chooses depends on [`AVMIDIControlChangeEvent.MessageType.bankSelect`](../avmidicontrolchangeevent/messagetype-swift.enum/bankselect.md) events sent prior to this event.
