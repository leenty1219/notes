---
title: "ASCredentialIdentityStoreError"
path: /documentation/authenticationservices/ascredentialidentitystoreerror
url: https://developer.apple.com/documentation/authenticationservices/ascredentialidentitystoreerror
kind: struct
module: Authentication Services
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+"
---

# ASCredentialIdentityStoreError

*Structure*

A credential identity store error.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+

```swift
struct ASCredentialIdentityStoreError
```

## Topics

### Error domain

- [`errorDomain`](ascredentialidentitystoreerror/errordomain.md)
- [`ASCredentialIdentityStoreErrorDomain`](ascredentialidentitystoreerrordomain.md) — The domain for a credential identity store error.
- [`internalError`](ascredentialidentitystoreerror/internalerror.md) — The operation failed due to an internal error.
- [`storeBusy`](ascredentialidentitystoreerror/storebusy.md) — The operation failed because the credential identity store is busy.
- [`storeDisabled`](ascredentialidentitystoreerror/storedisabled.md) — The operation failed because the credential identity store is disabled.
- [`ASCredentialIdentityStoreError.Code`](ascredentialidentitystoreerror/code.md) — Constants that represent credential identity store error codes.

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

- [`ASCredentialIdentityStoreErrorDomain`](ascredentialidentitystoreerrordomain.md) — The domain for a credential identity store error.
- [`ASCredentialIdentityStoreError.Code`](ascredentialidentitystoreerror/code.md) — Constants that represent credential identity store error codes.
