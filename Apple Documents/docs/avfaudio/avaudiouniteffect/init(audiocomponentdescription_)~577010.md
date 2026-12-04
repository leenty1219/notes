---
title: "init(audioComponentDescription:)"
path: /documentation/avfaudio/avaudiouniteffect/init(audiocomponentdescription:)
url: https://developer.apple.com/documentation/avfaudio/avaudiouniteffect/init(audiocomponentdescription:)
kind: init
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# init(audioComponentDescription:)

*Initializer*

Creates an audio unit effect object with the specified description.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
init(audioComponentDescription: AudioComponentDescription)
```

## Parameters

- `audioComponentDescription`: The description of the audio unit to create.

  The `audioComponentDescription` must be one of these types `kAudioUnitType_Effect`, `kAudioUnitType_MusicEffect`, `kAudioUnitType_Panner`, `kAudioUnitType_RemoteEffect`, or `kAudioUnitType_RemoteMusicEffect`.

## Return Value

A new `AVAudioUnitEffect` instance.
