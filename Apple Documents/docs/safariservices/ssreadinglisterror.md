---
title: "SSReadingListError"
path: /documentation/safariservices/ssreadinglisterror
url: https://developer.apple.com/documentation/safariservices/ssreadinglisterror
kind: struct
module: Safari Services
platforms: "iOS 7.0+, iPadOS 7.0+, visionOS 1.0+"
---

# SSReadingListError

*Structure*

A Safari Reading List error.

**Availability:** iOS 7.0+, iPadOS 7.0+, visionOS 1.0+

```swift
struct SSReadingListError
```

## Topics

### Type Properties

- [`errorDomain`](ssreadinglisterror/errordomain.md)
- [`urlSchemeNotAllowed`](ssreadinglisterror/urlschemenotallowed.md)

## Relationships

### Conforms To

- [`CustomNSError`](../foundation/customnserror.md) — A specialized error that provides a domain, error code, and user-info dictionary.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Error`](../swift/error.md) — A type representing an error value that can be thrown.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Safari Reading List

- [`SSReadingList`](ssreadinglist.md) — An object for adding items to a user’s Safari Reading List.
- [`SSReadingListErrorDomain`](ssreadinglisterrordomain.md) — The domain for Safari Reading List errors.
- [`SSReadingListError.Code`](ssreadinglisterror/code.md) — Messages that describe a Safari Reading List error.
