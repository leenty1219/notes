---
title: "AUAudioUnit"
path: /documentation/avfaudio/avaudiounit/auaudiounit
url: https://developer.apple.com/documentation/avfaudio/avaudiounit/auaudiounit
kind: property
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+"
---

# AUAudioUnit

*Instance Property*

The audio unit class wrapping or underlying the implementation’s audio unit.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+

```occ
@property (nonatomic, readonly) AUAudioUnit * AUAudioUnit;
```

## See Also

### Getting Audio Unit values

- [`audioComponentDescription`](audiocomponentdescription.md) — The audio component description that represents the underlying Core Audio audio unit.
- [`manufacturerName`](manufacturername.md) — The name of the manufacturer of the audio unit.
- [`name`](name.md) — The name of the audio unit.
- [`version`](version.md) — The version number of the audio unit.
