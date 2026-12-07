---
title: "preferredMicrophoneInjectionMode"
path: /documentation/avfaudio/avaudiosession/preferredmicrophoneinjectionmode
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/preferredmicrophoneinjectionmode
kind: property
module: AVFAudio
platforms: "iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+, visionOS 2.2+"
---

# preferredMicrophoneInjectionMode

*Instance Property*

The preferred mode of injecting audio into another app’s input stream.

**Availability:** iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+, visionOS 2.2+

```swift
var preferredMicrophoneInjectionMode: AVAudioSession.MicrophoneInjectionMode { get }
```

## See Also

### Enabling adding audio to calls

- [`isMicrophoneInjectionAvailable`](ismicrophoneinjectionavailable.md) — A Boolean value that indicates whether microphone injection is available.
- [`setPreferredMicrophoneInjectionMode(_:)`](setpreferredmicrophoneinjectionmode(__)~4d1da2.md) — Sets the preferred mode of injecting audio into another app’s input stream.
- [`AVAudioSession.MicrophoneInjectionMode`](microphoneinjectionmode.md) — The modes of injecting audio into another app’s input stream.
- [`microphoneInjectionCapabilitiesChangeNotification`](microphoneinjectioncapabilitieschangenotification.md) — A notification the system posts when its capability to inject audio into an input stream changes.
