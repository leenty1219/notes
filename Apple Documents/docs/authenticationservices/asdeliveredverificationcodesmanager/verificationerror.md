---
title: "ASDeliveredVerificationCodesManager.VerificationError"
path: /documentation/authenticationservices/asdeliveredverificationcodesmanager/verificationerror
url: https://developer.apple.com/documentation/authenticationservices/asdeliveredverificationcodesmanager/verificationerror
kind: struct
module: Authentication Services
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# ASDeliveredVerificationCodesManager.VerificationError

*Structure*

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
struct VerificationError
```

## Topics

### Initializers

- [`init(_:userInfo:)`](verificationerror/init(__userinfo_)~4add9b.md)

### Instance Properties

- [`code`](verificationerror/code-swift.property.md)

### Type Properties

- [`appIsNotEnabledCredentialProvider`](verificationerror/appisnotenabledcredentialprovider.md)
- [`failed`](verificationerror/failed.md)
- [`userPermissionDenied`](verificationerror/userpermissiondenied.md)

### Enumerations

- [`ASDeliveredVerificationCodesManager.VerificationError.Code`](verificationerror/code-swift.enum.md)

## Relationships

### Conforms To

- [`CustomNSError`](../../foundation/customnserror.md) — A specialized error that provides a domain, error code, and user-info dictionary.
- [`Error`](../../swift/error.md) — A type representing an error value that can be thrown.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
