---
title: "AVSpeechSynthesizer.PersonalVoiceAuthorizationStatus"
path: /documentation/avfaudio/avspeechsynthesizer/personalvoiceauthorizationstatus-swift.enum
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesizer/personalvoiceauthorizationstatus-swift.enum
kind: enum
module: AVFAudio
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# AVSpeechSynthesizer.PersonalVoiceAuthorizationStatus

*Enumeration*

An enumeration that models the personal voices authorization status.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
enum PersonalVoiceAuthorizationStatus
```

## Topics

### Creating an authorization status

- [`init(rawValue:)`](personalvoiceauthorizationstatus-swift.enum/init(rawvalue_)~856649.md)

### Checking authorization status

- [`AVSpeechSynthesizer.PersonalVoiceAuthorizationStatus.authorized`](personalvoiceauthorizationstatus-swift.enum/authorized.md) — The user granted your app’s request to use personal voices.
- [`AVSpeechSynthesizer.PersonalVoiceAuthorizationStatus.denied`](personalvoiceauthorizationstatus-swift.enum/denied.md) — The user denied your app’s request to use personal voices.
- [`AVSpeechSynthesizer.PersonalVoiceAuthorizationStatus.notDetermined`](personalvoiceauthorizationstatus-swift.enum/notdetermined.md) — The app hasn’t requested authorization to use personal voices.
- [`AVSpeechSynthesizer.PersonalVoiceAuthorizationStatus.unsupported`](personalvoiceauthorizationstatus-swift.enum/unsupported.md) — The device doesn’t support personal voices.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Enabling personal voices

- [`personalVoiceAuthorizationStatus`](personalvoiceauthorizationstatus-swift.type.property.md) — Your app’s authorization to use personal voices.
- [`availableVoicesDidChangeNotification`](availablevoicesdidchangenotification.md) — A notification that indicates a change in available voices for speech synthesis.
- [`requestPersonalVoiceAuthorization(completionHandler:)`](requestpersonalvoiceauthorization(completionhandler_)~02c8bb.md) — Prompts the user to authorize your app to use personal voices.
