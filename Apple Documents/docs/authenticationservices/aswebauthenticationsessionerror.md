---
title: "ASWebAuthenticationSessionError"
path: /documentation/authenticationservices/aswebauthenticationsessionerror
url: https://developer.apple.com/documentation/authenticationservices/aswebauthenticationsessionerror
kind: struct
module: Authentication Services
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 12.0+, macOS 10.15+, tvOS 16.0+, visionOS 1.0+, watchOS 6.2+"
---

# ASWebAuthenticationSessionError

*Structure*

Errors that a web authentication session can generate.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 12.0+, macOS 10.15+, tvOS 16.0+, visionOS 1.0+, watchOS 6.2+

```swift
struct ASWebAuthenticationSessionError
```

## Topics

### Error Domain

- [`ASWebAuthenticationSessionErrorDomain`](aswebauthenticationsessionerrordomain.md) — The error domain for a web authentication session.
- [`errorDomain`](aswebauthenticationsessionerror/errordomain.md)

### Error Codes

- [`canceledLogin`](aswebauthenticationsessionerror/canceledlogin.md) — The login has been canceled.
- [`presentationContextNotProvided`](aswebauthenticationsessionerror/presentationcontextnotprovided.md) — A context wasn’t provided.
- [`presentationContextInvalid`](aswebauthenticationsessionerror/presentationcontextinvalid.md) — The context was invalid.
- [`ASWebAuthenticationSessionError.Code`](aswebauthenticationsessionerror/code.md) — The error code for a web authentication session error.

## Relationships

### Conforms To

- [`CustomNSError`](../foundation/customnserror.md) — A specialized error that provides a domain, error code, and user-info dictionary.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Error`](../swift/error.md) — A type representing an error value that can be thrown.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Recognizing Errors

- [`ASWebAuthenticationSessionErrorDomain`](aswebauthenticationsessionerrordomain.md) — The error domain for a web authentication session.
- [`ASWebAuthenticationSessionError.Code`](aswebauthenticationsessionerror/code.md) — The error code for a web authentication session error.
