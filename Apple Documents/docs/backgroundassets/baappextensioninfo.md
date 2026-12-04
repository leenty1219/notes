---
title: "BAAppExtensionInfo"
path: /documentation/backgroundassets/baappextensioninfo
url: https://developer.apple.com/documentation/backgroundassets/baappextensioninfo
kind: class
module: Background Assets
platforms: "iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+"
---

# BAAppExtensionInfo

*Class*

**Availability:** iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+

```swift
class BAAppExtensionInfo
```

## Topics

### Getting the size of the remaining downloads

- [`restrictedEssentialDownloadSizeRemaining`](baappextensioninfo/restrictedessentialdownloadsizeremaining-5r8v0.md)
- [`restrictedDownloadSizeRemaining`](baappextensioninfo/restricteddownloadsizeremaining-4hea4.md)

### Initializers

- [`init(coder:)`](baappextensioninfo/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Checking for asset updates

- [`downloads(for:manifestURL:extensionInfo:)`](badownloaderextension-qwaw/downloads(for_manifesturl_extensioninfo_)~9c0258.md)
- [`BAContentRequest`](bacontentrequest.md) — A type that indicates the purpose of a content download request.
