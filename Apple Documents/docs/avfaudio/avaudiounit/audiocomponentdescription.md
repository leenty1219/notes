---
title: "audioComponentDescription"
path: /documentation/avfaudio/avaudiounit/audiocomponentdescription
url: https://developer.apple.com/documentation/avfaudio/avaudiounit/audiocomponentdescription
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# audioComponentDescription

*Instance Property*

The audio component description that represents the underlying Core Audio audio unit.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
var audioComponentDescription: AudioComponentDescription { get }
```

## See Also

### Related Documentation

- [`withAudioUnit(_:)`](withaudiounit(__)-66uo7~255661.md) — Provides scoped access to the audio unit’s AudioUnit
- [`withAudioUnit(_:)`](withaudiounit(__)-6c2ze~76a18a.md) — Provides scoped access to the audio unit’s AudioUnit

### Getting Audio Unit values

- [`manufacturerName`](manufacturername.md) — The name of the manufacturer of the audio unit.
- [`name`](name.md) — The name of the audio unit.
- [`version`](version.md) — The version number of the audio unit.
