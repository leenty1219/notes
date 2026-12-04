---
title: "init()"
path: /documentation/avfaudio/avaudiosequencer/init()
url: https://developer.apple.com/documentation/avfaudio/avaudiosequencer/init()
kind: init
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# init()

*Initializer*

Creates an audio sequencer object.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
init()
```

## Discussion

Use this initializer to create a sequencer with tracks that only send events to external MIDI endpoints.

## See Also

### Creating an audio sequencer

- [`init(audioEngine:)`](init(audioengine_)~ed3698.md) — Creates an audio sequencer that the framework attaches to an audio engine instance.
