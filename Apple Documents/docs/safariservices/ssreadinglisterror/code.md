---
title: "SSReadingListError.Code"
path: /documentation/safariservices/ssreadinglisterror/code
url: https://developer.apple.com/documentation/safariservices/ssreadinglisterror/code
kind: enum
module: Safari Services
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, visionOS 1.0+"
---

# SSReadingListError.Code

*Enumeration*

Messages that describe a Safari Reading List error.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, visionOS 1.0+

```swift
enum Code
```
*Platforms: iOS, iPadOS, Mac Catalyst, visionOS*

```swift
enum SSReadingListErrorCode
```
*Platforms: Mac Catalyst*

## Topics

### Constants

- [`SSReadingListError.Code.urlSchemeNotAllowed`](code/urlschemenotallowed.md)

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

### Safari Reading List

- [`SSReadingList`](../ssreadinglist.md) — An object for adding items to a user’s Safari Reading List.
- [`SSReadingListErrorDomain`](../ssreadinglisterrordomain.md) — The domain for Safari Reading List errors.
- [`SSReadingListError`](../ssreadinglisterror.md) — A Safari Reading List error.
