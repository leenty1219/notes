---
title: "stopNote(_:onChannel:)"
path: /documentation/avfaudio/avaudiounitmidiinstrument/stopnote(_:onchannel:)
url: https://developer.apple.com/documentation/avfaudio/avaudiounitmidiinstrument/stopnote(_:onchannel:)
kind: method
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# stopNote(_:onChannel:)

*Instance Method*

Sends a MIDI Note Off event to the instrument.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
func stopNote(_ note: UInt8, onChannel channel: UInt8)
```

## Parameters

- `note`: The note number (key) to stop. The valid range is `0` to `127`.
- `channel`: The channel number to send the event to. The valid range is `0` to `15`.

## See Also

### Starting and stopping play

- [`startNote(_:withVelocity:onChannel:)`](startnote(__withvelocity_onchannel_)~ab5402.md) — Sends a MIDI Note On event to the instrument.
