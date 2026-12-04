---
title: "init(audioComponentDescription:)"
path: /documentation/avfaudio/avaudiounitgenerator/init(audiocomponentdescription:)
url: https://developer.apple.com/documentation/avfaudio/avaudiounitgenerator/init(audiocomponentdescription:)
kind: init
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# init(audioComponentDescription:)

*Initializer*

Creates a generator audio unit with the specified description.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
init(audioComponentDescription: AudioComponentDescription)
```

## Parameters

- `audioComponentDescription`: The audio component description.

## Return Value

A new `AVAudioUnitGenerator` instance.

## Discussion

The [`AudioComponentDescription`](../../audiotoolbox/audiocomponentdescription.md) structure `componentType` field must be `kAudioUnitType_Generator` or [`kAudioUnitType_RemoteGenerator`](../../audiotoolbox/kaudiounittype_remotegenerator.md).
