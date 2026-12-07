---
title: "requestMicrophoneInjectionPermission(completionHandler:)"
path: /documentation/avfaudio/avaudioapplication/requestmicrophoneinjectionpermission(completionhandler:)
url: https://developer.apple.com/documentation/avfaudio/avaudioapplication/requestmicrophoneinjectionpermission(completionhandler:)
kind: method
module: AVFAudio
platforms: "iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+, visionOS 2.2+"
---

# requestMicrophoneInjectionPermission(completionHandler:)

*Type Method*

Requests the app’s permission to add audio to calls.

**Availability:** iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+, visionOS 2.2+

```swift
class func requestMicrophoneInjectionPermission(completionHandler response: @escaping @Sendable (AVAudioApplication.MicrophoneInjectionPermission) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, visionOS*

```swift
class func requestMicrophoneInjectionPermission() async -> AVAudioApplication.MicrophoneInjectionPermission
```
*Platforms: iOS, iPadOS, Mac Catalyst, visionOS*

## Discussion

The system immediately returns a response if a person has already granted or denied the app permission, or if the service is in a disabled state.  Otherwise, it presents a dialog to request permission and returns a result when a person dismisses the UI.

## See Also

### Managing microphone injection permission

- [`microphoneInjectionPermission`](microphoneinjectionpermission-swift.property.md) — A value that indicates an app’s permission to add audio to calls.
- [`AVAudioApplication.MicrophoneInjectionPermission`](microphoneinjectionpermission-swift.enum.md) — Constants that indicate an app’s permission to add audio to calls.
