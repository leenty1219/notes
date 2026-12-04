---
title: "microphoneInjectionPermission"
path: /documentation/avfaudio/avaudioapplication/microphoneinjectionpermission-swift.property
url: https://developer.apple.com/documentation/avfaudio/avaudioapplication/microphoneinjectionpermission-swift.property
kind: property
module: AVFAudio
platforms: "iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+, visionOS 2.2+"
---

# microphoneInjectionPermission

*Instance Property*

A value that indicates an app’s permission to add audio to calls.

**Availability:** iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+, visionOS 2.2+

```swift
var microphoneInjectionPermission: AVAudioApplication.MicrophoneInjectionPermission { get }
```

## See Also

### Managing microphone injection permission

- [`requestMicrophoneInjectionPermission(completionHandler:)`](requestmicrophoneinjectionpermission(completionhandler_)~6322b7.md) — Requests the app’s permission to add audio to calls.
- [`AVAudioApplication.MicrophoneInjectionPermission`](microphoneinjectionpermission-swift.enum.md) — Constants that indicate an app’s permission to add audio to calls.
