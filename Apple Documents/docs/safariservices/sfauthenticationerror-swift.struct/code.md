---
title: "SFAuthenticationError.Code"
path: /documentation/safariservices/sfauthenticationerror-swift.struct/code
url: https://developer.apple.com/documentation/safariservices/sfauthenticationerror-swift.struct/code
kind: enum
module: Safari Services
platforms: "iOS 11.0+ (deprecated 12.0), iPadOS 11.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# SFAuthenticationError.Code

*Enumeration*

Messages that describe an authentication error.

**Availability:** iOS 11.0+ (deprecated 12.0), iPadOS 11.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1)

```swift
enum Code
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
enum SFAuthenticationError
```
*Platforms: Mac Catalyst*

## Topics

### Enumeration Cases

- [`SFAuthenticationError.Code.canceledLogin`](code/canceledlogin.md) *(deprecated)*

### Initializers

- [`init(rawValue:)`](code/init(rawvalue_)~856649.md) *(deprecated)*

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Deprecated

- [`SFContentBlockerErrorDomain`](../sfcontentblockererrordomain.md) — The domain for content blocker errors. *(deprecated)*
- [`SFContentBlockerErrorCode`](../sfcontentblockererrorcode.md) — Messages that describe a content blocker error. *(deprecated)*
- [`SFAuthenticationSession`](../sfauthenticationsession.md) — A class that manages sharing a one-time login between Safari and an app, which can also provide automatic login for associated apps. *(deprecated)*
- [`SFAuthenticationError`](../sfauthenticationerror-swift.struct.md) — An authentication error. *(deprecated)*
- [`SFAuthenticationErrorDomain`](../sfauthenticationerrordomain.md) — The domain for authentication errors. *(deprecated)*
