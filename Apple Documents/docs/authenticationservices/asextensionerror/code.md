---
title: "ASExtensionError.Code"
path: /documentation/authenticationservices/asextensionerror/code
url: https://developer.apple.com/documentation/authenticationservices/asextensionerror/code
kind: enum
module: Authentication Services
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+"
---

# ASExtensionError.Code

*Enumeration*

The codes for a credential provider extension error.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+

```swift
enum Code
```

## Topics

### Codes

- [`ASExtensionError.Code.credentialIdentityNotFound`](code/credentialidentitynotfound.md) — The credential identity was not found.
- [`ASExtensionError.Code.failed`](code/failed.md) — The operation failed.
- [`ASExtensionError.Code.userCanceled`](code/usercanceled.md) — The user canceled the operation.
- [`ASExtensionError.Code.userInteractionRequired`](code/userinteractionrequired.md) — User interaction is required.

### Enumeration Cases

- [`ASExtensionError.Code.matchedExcludedCredential`](code/matchedexcludedcredential.md) — This error should only be used for a passkey registration request, if the @c excludedCredentials property matches a known passkey.

### Initializers

- [`init(rawValue:)`](code/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Recognizing errors

- [`ASExtensionError`](../asextensionerror.md) — A credential provider extension error.
- [`ASExtensionErrorDomain`](../asextensionerrordomain.md) — The domain for a credential provider extension error.
