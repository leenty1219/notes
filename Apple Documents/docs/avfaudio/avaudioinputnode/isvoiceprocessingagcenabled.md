---
title: "isVoiceProcessingAGCEnabled"
path: /documentation/avfaudio/avaudioinputnode/isvoiceprocessingagcenabled
url: https://developer.apple.com/documentation/avfaudio/avaudioinputnode/isvoiceprocessingagcenabled
kind: property
module: AVFAudio
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# isVoiceProcessingAGCEnabled

*Instance Property*

A Boolean that indicates whether automatic gain control on the processed microphone uplink signal is active.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var isVoiceProcessingAGCEnabled: Bool { get set }
```

## Discussion

This property is in an enabled state by default.

## See Also

### Configuring voice processing

- [`isVoiceProcessingInputMuted`](isvoiceprocessinginputmuted.md) — A Boolean that indicates whether the input of the voice processing unit is in a muted state.
- [`isVoiceProcessingBypassed`](isvoiceprocessingbypassed.md) — A Boolean that indicates whether the node bypasses all microphone uplink processing of the voice-processing unit.
- [`voiceProcessingOtherAudioDuckingConfiguration`](voiceprocessingotheraudioduckingconfiguration.md) — The ducking configuration of nonvoice audio.
- [`AVAudioVoiceProcessingOtherAudioDuckingConfiguration`](../avaudiovoiceprocessingotheraudioduckingconfiguration.md) — The configuration of ducking non-voice audio.
