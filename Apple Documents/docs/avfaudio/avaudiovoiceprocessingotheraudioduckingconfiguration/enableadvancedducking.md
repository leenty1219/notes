---
title: "enableAdvancedDucking"
path: /documentation/avfaudio/avaudiovoiceprocessingotheraudioduckingconfiguration/enableadvancedducking
url: https://developer.apple.com/documentation/avfaudio/avaudiovoiceprocessingotheraudioduckingconfiguration/enableadvancedducking
kind: property
module: AVFAudio
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# enableAdvancedDucking

*Instance Property*

Enables advanced ducking which ducks other audio based on the presence of voice activity from local and remote chat participants.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
var enableAdvancedDucking: ObjCBool
```

## See Also

### Configuring ducking

- [`duckingLevel`](duckinglevel.md) — The ducking level of other audio.
- [`AVAudioVoiceProcessingOtherAudioDuckingConfiguration.Level`](level.md) — Constants that define the supported ducking levels.
