---
title: "HTTPCookie.AcceptPolicy"
path: /documentation/foundation/httpcookie/acceptpolicy
url: https://developer.apple.com/documentation/foundation/httpcookie/acceptpolicy
kind: enum
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# HTTPCookie.AcceptPolicy

*Enumeration*

Cookie acceptance policies implemented by the [`HTTPCookieStorage`](../httpcookiestorage.md) class.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum AcceptPolicy
```

## Topics

### Policies

- [`HTTPCookie.AcceptPolicy.always`](acceptpolicy/always.md) — Accept all cookies.
- [`HTTPCookie.AcceptPolicy.never`](acceptpolicy/never.md) — Reject all cookies.
- [`HTTPCookie.AcceptPolicy.onlyFromMainDocumentDomain`](acceptpolicy/onlyfrommaindocumentdomain.md) — Accept cookies only from the main document domain.

### Initializers

- [`init(rawValue:)`](acceptpolicy/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
