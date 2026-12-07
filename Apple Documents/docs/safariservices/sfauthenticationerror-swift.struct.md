---
title: "SFAuthenticationError"
path: /documentation/safariservices/sfauthenticationerror-swift.struct
url: https://developer.apple.com/documentation/safariservices/sfauthenticationerror-swift.struct
kind: struct
module: Safari Services
platforms: "iOS 11.0+ (deprecated 12.0), iPadOS 11.0+ (deprecated 12.0)"
---

# SFAuthenticationError

*Structure*

An authentication error.

**Availability:** iOS 11.0+ (deprecated 12.0), iPadOS 11.0+ (deprecated 12.0)

```swift
struct SFAuthenticationError
```

## Topics

### Type Properties

- [`canceledLogin`](sfauthenticationerror-swift.struct/canceledlogin.md) *(deprecated)*
- [`errorDomain`](sfauthenticationerror-swift.struct/errordomain.md) *(deprecated)*

## Relationships

### Conforms To

- [`CustomNSError`](../foundation/customnserror.md) — A specialized error that provides a domain, error code, and user-info dictionary.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Error`](../swift/error.md) — A type representing an error value that can be thrown.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Deprecated

- [`SFContentBlockerErrorDomain`](sfcontentblockererrordomain.md) — The domain for content blocker errors. *(deprecated)*
- [`SFContentBlockerErrorCode`](sfcontentblockererrorcode.md) — Messages that describe a content blocker error. *(deprecated)*
- [`SFAuthenticationSession`](sfauthenticationsession.md) — A class that manages sharing a one-time login between Safari and an app, which can also provide automatic login for associated apps. *(deprecated)*
- [`SFAuthenticationError.Code`](sfauthenticationerror-swift.struct/code.md) — Messages that describe an authentication error. *(deprecated)*
- [`SFAuthenticationErrorDomain`](sfauthenticationerrordomain.md) — The domain for authentication errors. *(deprecated)*
