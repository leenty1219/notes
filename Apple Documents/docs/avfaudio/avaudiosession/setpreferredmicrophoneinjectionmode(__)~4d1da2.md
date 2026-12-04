---
title: "setPreferredMicrophoneInjectionMode(_:)"
path: /documentation/avfaudio/avaudiosession/setpreferredmicrophoneinjectionmode(_:)
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/setpreferredmicrophoneinjectionmode(_:)
kind: method
module: AVFAudio
platforms: "iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+, visionOS 2.2+"
---

# setPreferredMicrophoneInjectionMode(_:)

*Instance Method*

Sets the preferred mode of injecting audio into another app’s input stream.

**Availability:** iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+, visionOS 2.2+

```swift
func setPreferredMicrophoneInjectionMode(_ inValue: AVAudioSession.MicrophoneInjectionMode) throws
```

## Parameters

- `inValue`: The preferred microphone injection mode.

## See Also

### Enabling adding audio to calls

- [`isMicrophoneInjectionAvailable`](ismicrophoneinjectionavailable.md) — A Boolean value that indicates whether microphone injection is available.
- [`preferredMicrophoneInjectionMode`](preferredmicrophoneinjectionmode.md) — The preferred mode of injecting audio into another app’s input stream.
- [`AVAudioSession.MicrophoneInjectionMode`](microphoneinjectionmode.md) — The modes of injecting audio into another app’s input stream.
- [`microphoneInjectionCapabilitiesChangeNotification`](microphoneinjectioncapabilitieschangenotification.md) — A notification the system posts when its capability to inject audio into an input stream changes.
