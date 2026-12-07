---
title: "AVAudioVoiceProcessingOtherAudioDuckingConfiguration"
path: /documentation/avfaudio/avaudiovoiceprocessingotheraudioduckingconfiguration
url: https://developer.apple.com/documentation/avfaudio/avaudiovoiceprocessingotheraudioduckingconfiguration
kind: struct
module: AVFAudio
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# AVAudioVoiceProcessingOtherAudioDuckingConfiguration

*Structure*

The configuration of ducking non-voice audio.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
struct AVAudioVoiceProcessingOtherAudioDuckingConfiguration
```

## Topics

### Creating a ducking configuration

- [`init()`](avaudiovoiceprocessingotheraudioduckingconfiguration/init().md)
- [`init(enableAdvancedDucking:duckingLevel:)`](avaudiovoiceprocessingotheraudioduckingconfiguration/init(enableadvancedducking_duckinglevel_)~ef8fb3.md)

### Configuring ducking

- [`enableAdvancedDucking`](avaudiovoiceprocessingotheraudioduckingconfiguration/enableadvancedducking.md) — Enables advanced ducking which ducks other audio based on the presence of voice activity from local and remote chat participants.
- [`duckingLevel`](avaudiovoiceprocessingotheraudioduckingconfiguration/duckinglevel.md) — The ducking level of other audio.
- [`AVAudioVoiceProcessingOtherAudioDuckingConfiguration.Level`](avaudiovoiceprocessingotheraudioduckingconfiguration/level.md) — Constants that define the supported ducking levels.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Configuring voice processing

- [`isVoiceProcessingInputMuted`](avaudioinputnode/isvoiceprocessinginputmuted.md) — A Boolean that indicates whether the input of the voice processing unit is in a muted state.
- [`isVoiceProcessingBypassed`](avaudioinputnode/isvoiceprocessingbypassed.md) — A Boolean that indicates whether the node bypasses all microphone uplink processing of the voice-processing unit.
- [`isVoiceProcessingAGCEnabled`](avaudioinputnode/isvoiceprocessingagcenabled.md) — A Boolean that indicates whether automatic gain control on the processed microphone uplink signal is active.
- [`voiceProcessingOtherAudioDuckingConfiguration`](avaudioinputnode/voiceprocessingotheraudioduckingconfiguration.md) — The ducking configuration of nonvoice audio.
