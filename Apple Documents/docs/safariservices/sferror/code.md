---
title: "SFError.Code"
path: /documentation/safariservices/sferror/code
url: https://developer.apple.com/documentation/safariservices/sferror/code
kind: enum
module: Safari Services
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.4+, macOS 10.12+, visionOS 1.0+"
---

# SFError.Code

*Enumeration*

Messages that describe a content blocker or Safari app extension error.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.4+, macOS 10.12+, visionOS 1.0+

```swift
enum Code
```
*Platforms: iOS, iPadOS, Mac Catalyst, visionOS*

```swift
enum SFErrorCode
```
*Platforms: Mac Catalyst, macOS*

## Topics

### Error Codes

- [`SFError.Code.loadingInterrupted`](code/loadinginterrupted.md) — There was an error loading the content blocker extension.
- [`SFError.Code.noAttachmentFound`](code/noattachmentfound.md) — The Content Blocker extension returned an [`NSExtensionItem`](../../foundation/nsextensionitem.md) that did not include an attachment.
- [`SFError.Code.noExtensionFound`](code/noextensionfound.md) — A Content Blocker or Safari app extension with the specified bundle identifier was not found, or the bundle identifier specified an extension that was not owned by you.

### Enumeration Cases

- [`SFError.Code.internalError`](code/internalerror.md)
- [`SFError.Code.maximumAttemptsExceeded`](code/maximumattemptsexceeded.md)
- [`SFError.Code.missingEntitlement`](code/missingentitlement.md)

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

### Miscellaneous errors

- [`SFError`](../sferror.md) — A content blocker or Safari app extension error.
- [`SFErrorDomain`](../sferrordomain.md) — The domain for content blocker or Safari app extension errors.
