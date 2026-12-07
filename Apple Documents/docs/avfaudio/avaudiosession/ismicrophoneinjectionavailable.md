---
title: "isMicrophoneInjectionAvailable"
path: /documentation/avfaudio/avaudiosession/ismicrophoneinjectionavailable
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/ismicrophoneinjectionavailable
kind: property
module: AVFAudio
platforms: "iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+, visionOS 2.2+"
---

# isMicrophoneInjectionAvailable

*Instance Property*

A Boolean value that indicates whether microphone injection is available.

**Availability:** iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+, visionOS 2.2+

```swift
var isMicrophoneInjectionAvailable: Bool { get }
```

## Discussion

Observe changes to the value of this property by registering for notifications of type [`microphoneInjectionCapabilitiesChangeNotification`](microphoneinjectioncapabilitieschangenotification.md).

## See Also

### Enabling adding audio to calls

- [`preferredMicrophoneInjectionMode`](preferredmicrophoneinjectionmode.md) — The preferred mode of injecting audio into another app’s input stream.
- [`setPreferredMicrophoneInjectionMode(_:)`](setpreferredmicrophoneinjectionmode(__)~4d1da2.md) — Sets the preferred mode of injecting audio into another app’s input stream.
- [`AVAudioSession.MicrophoneInjectionMode`](microphoneinjectionmode.md) — The modes of injecting audio into another app’s input stream.
- [`microphoneInjectionCapabilitiesChangeNotification`](microphoneinjectioncapabilitieschangenotification.md) — A notification the system posts when its capability to inject audio into an input stream changes.
