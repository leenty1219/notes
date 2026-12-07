---
title: "init(type:data:)"
path: /documentation/avfaudio/avmidimetaevent/init(type:data:)
url: https://developer.apple.com/documentation/avfaudio/avmidimetaevent/init(type:data:)
kind: init
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# init(type:data:)

*Initializer*

Creates an event with a MIDI meta event type and data.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
init(type: AVMIDIMetaEvent.EventType, data: Data)
```

## Parameters

- `type`: The meta event type.
- `data`: The data that contains the contents of the meta event.
