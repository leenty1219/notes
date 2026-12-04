---
title: "BAContentRequest"
path: /documentation/backgroundassets/bacontentrequest
url: https://developer.apple.com/documentation/backgroundassets/bacontentrequest
kind: enum
module: Background Assets
platforms: "iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+"
---

# BAContentRequest

*Enumeration*

A type that indicates the purpose of a content download request.

**Availability:** iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+

```swift
enum BAContentRequest
```

## Topics

### Content request types

- [`BAContentRequest.install`](bacontentrequest/install.md) — A content request resulting from the installation of the app.
- [`BAContentRequest.periodic`](bacontentrequest/periodic.md) — A content request resulting from a system request for updated content within the app.
- [`BAContentRequest.update`](bacontentrequest/update.md) — A content request resulting from an update of the app.
- [`BAContentRequest.languageChange`](bacontentrequest/languagechange.md) — A content request resulting from someone changing the app’s preferred language.

### Initializers

- [`init(rawValue:)`](bacontentrequest/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Checking for asset updates

- [`downloads(for:manifestURL:extensionInfo:)`](badownloaderextension-qwaw/downloads(for_manifesturl_extensioninfo_)~9c0258.md)
- [`BAAppExtensionInfo`](baappextensioninfo.md)
