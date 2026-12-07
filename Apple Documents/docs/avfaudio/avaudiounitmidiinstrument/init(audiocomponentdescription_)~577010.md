---
title: "init(audioComponentDescription:)"
path: /documentation/avfaudio/avaudiounitmidiinstrument/init(audiocomponentdescription:)
url: https://developer.apple.com/documentation/avfaudio/avaudiounitmidiinstrument/init(audiocomponentdescription:)
kind: init
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# init(audioComponentDescription:)

*Initializer*

Creates a MIDI instrument audio unit with the component description you specify.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
init(audioComponentDescription description: AudioComponentDescription)
```

## Parameters

- `description`: The description of the audio component.

## Return Value

A new [`AVAudioUnitMIDIInstrument`](../avaudiounitmidiinstrument.md) instance.

## Discussion

The component type must be `kAudioUnitType_MusicDevice` or `kAudioUnitType_RemoteInstrument`.
