---
title: "SFError"
path: /documentation/safariservices/sferror
url: https://developer.apple.com/documentation/safariservices/sferror
kind: struct
module: Safari Services
platforms: "iOS 10.0+, iPadOS 10.0+, visionOS 1.0+"
---

# SFError

*Structure*

A content blocker or Safari app extension error.

**Availability:** iOS 10.0+, iPadOS 10.0+, visionOS 1.0+

```swift
struct SFError
```

## Topics

### Error Codes

- [`loadingInterrupted`](sferror/loadinginterrupted.md)
- [`noAttachmentFound`](sferror/noattachmentfound.md)
- [`noExtensionFound`](sferror/noextensionfound.md)
- [`SFError.Code`](sferror/code.md) — Messages that describe a content blocker or Safari app extension error.

### Error Domain

- [`errorDomain`](sferror/errordomain.md)
- [`SFErrorDomain`](sferrordomain.md) — The domain for content blocker or Safari app extension errors.

### Type Properties

- [`internalError`](sferror/internalerror.md)
- [`maximumAttemptsExceeded`](sferror/maximumattemptsexceeded.md)
- [`missingEntitlement`](sferror/missingentitlement.md)

## Relationships

### Conforms To

- [`CustomNSError`](../foundation/customnserror.md) — A specialized error that provides a domain, error code, and user-info dictionary.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Error`](../swift/error.md) — A type representing an error value that can be thrown.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Miscellaneous errors

- [`SFError.Code`](sferror/code.md) — Messages that describe a content blocker or Safari app extension error.
- [`SFErrorDomain`](sferrordomain.md) — The domain for content blocker or Safari app extension errors.
