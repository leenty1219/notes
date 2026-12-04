---
title: "ASWebAuthenticationSessionError.Code"
path: /documentation/authenticationservices/aswebauthenticationsessionerror/code
url: https://developer.apple.com/documentation/authenticationservices/aswebauthenticationsessionerror/code
kind: enum
module: Authentication Services
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 12.0+, macOS 10.15+, tvOS 16.0+, visionOS 1.0+, watchOS 6.2+"
---

# ASWebAuthenticationSessionError.Code

*Enumeration*

The error code for a web authentication session error.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 12.0+, macOS 10.15+, tvOS 16.0+, visionOS 1.0+, watchOS 6.2+

```swift
enum Code
```

## Topics

### Codes

- [`ASWebAuthenticationSessionError.Code.canceledLogin`](code/canceledlogin.md) — The login has been canceled.
- [`ASWebAuthenticationSessionError.Code.presentationContextNotProvided`](code/presentationcontextnotprovided.md) — A context wasn’t provided.
- [`ASWebAuthenticationSessionError.Code.presentationContextInvalid`](code/presentationcontextinvalid.md) — The context was invalid.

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

### Recognizing Errors

- [`ASWebAuthenticationSessionError`](../aswebauthenticationsessionerror.md) — Errors that a web authentication session can generate.
- [`ASWebAuthenticationSessionErrorDomain`](../aswebauthenticationsessionerrordomain.md) — The error domain for a web authentication session.
