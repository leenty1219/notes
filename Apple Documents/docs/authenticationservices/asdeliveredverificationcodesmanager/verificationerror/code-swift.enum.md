---
title: "ASDeliveredVerificationCodesManager.VerificationError.Code"
path: /documentation/authenticationservices/asdeliveredverificationcodesmanager/verificationerror/code-swift.enum
url: https://developer.apple.com/documentation/authenticationservices/asdeliveredverificationcodesmanager/verificationerror/code-swift.enum
kind: enum
module: Authentication Services
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# ASDeliveredVerificationCodesManager.VerificationError.Code

*Enumeration*

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
enum Code
```

## Topics

### Operators

- [`~=(_:_:)`](code-swift.enum/~=(____)~93ba80.md)

### Enumeration Cases

- [`ASDeliveredVerificationCodesManager.VerificationError.Code.appIsNotEnabledCredentialProvider`](code-swift.enum/appisnotenabledcredentialprovider.md) — This error signals that the app is not actively enabled as a credential provider.
- [`ASDeliveredVerificationCodesManager.VerificationError.Code.failed`](code-swift.enum/failed.md)
- [`ASDeliveredVerificationCodesManager.VerificationError.Code.userPermissionDenied`](code-swift.enum/userpermissiondenied.md) — This error signals that the user had denied the requested operation.

## Relationships

### Conforms To

- [`Copyable`](../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
