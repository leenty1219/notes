---
title: "SFContentBlockerErrorCode"
path: /documentation/safariservices/sfcontentblockererrorcode
url: https://developer.apple.com/documentation/safariservices/sfcontentblockererrorcode
kind: enum
module: Safari Services
platforms: "iOS 9.0+ (deprecated 10.0), iPadOS 9.0+ (deprecated 10.0), Mac Catalyst 13.4+ (deprecated 13.4)"
---

# SFContentBlockerErrorCode

*Enumeration*

Messages that describe a content blocker error.

**Availability:** iOS 9.0+ (deprecated 10.0), iPadOS 9.0+ (deprecated 10.0), Mac Catalyst 13.4+ (deprecated 13.4)

```swift
enum SFContentBlockerErrorCode
```

## Topics

### Constants

- [`SFContentBlockerErrorCode.noExtensionFound`](sfcontentblockererrorcode/noextensionfound.md) *(deprecated)*
- [`SFContentBlockerErrorCode.noAttachmentFound`](sfcontentblockererrorcode/noattachmentfound.md) *(deprecated)*
- [`SFContentBlockerErrorCode.loadingInterrupted`](sfcontentblockererrorcode/loadinginterrupted.md) *(deprecated)*

### Initializers

- [`init(rawValue:)`](sfcontentblockererrorcode/init(rawvalue_)~856649.md) *(deprecated)*

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Deprecated

- [`SFContentBlockerErrorDomain`](sfcontentblockererrordomain.md) — The domain for content blocker errors. *(deprecated)*
- [`SFAuthenticationSession`](sfauthenticationsession.md) — A class that manages sharing a one-time login between Safari and an app, which can also provide automatic login for associated apps. *(deprecated)*
- [`SFAuthenticationError`](sfauthenticationerror-swift.struct.md) — An authentication error. *(deprecated)*
- [`SFAuthenticationError.Code`](sfauthenticationerror-swift.struct/code.md) — Messages that describe an authentication error. *(deprecated)*
- [`SFAuthenticationErrorDomain`](sfauthenticationerrordomain.md) — The domain for authentication errors. *(deprecated)*
