---
title: "ASCredentialIdentityStoreError.Code"
path: /documentation/authenticationservices/ascredentialidentitystoreerror/code
url: https://developer.apple.com/documentation/authenticationservices/ascredentialidentitystoreerror/code
kind: enum
module: Authentication Services
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+"
---

# ASCredentialIdentityStoreError.Code

*Enumeration*

Constants that represent credential identity store error codes.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+

```swift
enum Code
```

## Topics

### Codes

- [`ASCredentialIdentityStoreError.Code.internalError`](code/internalerror.md) — The operation failed due to an internal error.
- [`ASCredentialIdentityStoreError.Code.storeBusy`](code/storebusy.md) — The operation failed because the credential identity store is busy.
- [`ASCredentialIdentityStoreError.Code.storeDisabled`](code/storedisabled.md) — The operation failed because the credential identity store is disabled.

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

- [`ASCredentialIdentityStoreError`](../ascredentialidentitystoreerror.md) — A credential identity store error.
- [`ASCredentialIdentityStoreErrorDomain`](../ascredentialidentitystoreerrordomain.md) — The domain for a credential identity store error.
