---
title: "DeliveredVerificationCodesManager"
path: /documentation/authenticationservices/deliveredverificationcodesmanager
url: https://developer.apple.com/documentation/authenticationservices/deliveredverificationcodesmanager
kind: struct
module: AuthenticationServices
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# DeliveredVerificationCodesManager

*Structure*

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
@MainActor struct DeliveredVerificationCodesManager
```

## Topics

### Instance Methods

- [`consumeOneTimeCode(_:)`](deliveredverificationcodesmanager/consumeonetimecode(__)~7f1ef5.md) — Mark a one-time code as “consumed” by the current process.
- [`oneTimeCodes(preferredDuration:)`](deliveredverificationcodesmanager/onetimecodes(preferredduration_)~4aa6d2.md) — Stream one-time codes received by the system.

### Type Aliases

- [`DeliveredVerificationCodesManager.VerificationError`](deliveredverificationcodesmanager/verificationerror.md)

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
