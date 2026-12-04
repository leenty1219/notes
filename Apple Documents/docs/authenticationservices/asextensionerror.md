---
title: "ASExtensionError"
path: /documentation/authenticationservices/asextensionerror
url: https://developer.apple.com/documentation/authenticationservices/asextensionerror
kind: struct
module: Authentication Services
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+"
---

# ASExtensionError

*Structure*

A credential provider extension error.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+

```swift
struct ASExtensionError
```

## Topics

### Identifying the error domain

- [`errorDomain`](asextensionerror/errordomain.md)
- [`ASExtensionErrorDomain`](asextensionerrordomain.md) — The domain for a credential provider extension error.

### Error codes

- [`credentialIdentityNotFound`](asextensionerror/credentialidentitynotfound.md) — The credential identity was not found.
- [`failed`](asextensionerror/failed.md) — The operation failed.
- [`userCanceled`](asextensionerror/usercanceled.md) — The user canceled the operation.
- [`userInteractionRequired`](asextensionerror/userinteractionrequired.md) — User interaction is required.
- [`ASExtensionError.Code`](asextensionerror/code.md) — The codes for a credential provider extension error.

### Type Properties

- [`matchedExcludedCredential`](asextensionerror/matchedexcludedcredential.md)

## Relationships

### Conforms To

- [`CustomNSError`](../foundation/customnserror.md) — A specialized error that provides a domain, error code, and user-info dictionary.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Error`](../swift/error.md) — A type representing an error value that can be thrown.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Recognizing errors

- [`ASExtensionErrorDomain`](asextensionerrordomain.md) — The domain for a credential provider extension error.
- [`ASExtensionError.Code`](asextensionerror/code.md) — The codes for a credential provider extension error.
