---
title: "requestPersonalVoiceAuthorization(completionHandler:)"
path: /documentation/avfaudio/avspeechsynthesizer/requestpersonalvoiceauthorization(completionhandler:)
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesizer/requestpersonalvoiceauthorization(completionhandler:)
kind: method
module: AVFAudio
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# requestPersonalVoiceAuthorization(completionHandler:)

*Type Method*

Prompts the user to authorize your app to use personal voices.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
class func requestPersonalVoiceAuthorization(completionHandler handler: @escaping @Sendable (AVSpeechSynthesizer.PersonalVoiceAuthorizationStatus) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
class func requestPersonalVoiceAuthorization() async -> AVSpeechSynthesizer.PersonalVoiceAuthorizationStatus
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `handler`: A completion handler that the system calls after the user responds to a request to authorize use of personal voices, which receives the authorization status as an argument.

## Discussion

## See Also

### Enabling personal voices

- [`personalVoiceAuthorizationStatus`](personalvoiceauthorizationstatus-swift.type.property.md) — Your app’s authorization to use personal voices.
- [`availableVoicesDidChangeNotification`](availablevoicesdidchangenotification.md) — A notification that indicates a change in available voices for speech synthesis.
- [`AVSpeechSynthesizer.PersonalVoiceAuthorizationStatus`](personalvoiceauthorizationstatus-swift.enum.md) — An enumeration that models the personal voices authorization status.
