---
title: "SSReadingList"
path: /documentation/safariservices/ssreadinglist
url: https://developer.apple.com/documentation/safariservices/ssreadinglist
kind: class
module: Safari Services
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, visionOS 1.0+"
---

# SSReadingList

*Class*

An object for adding items to a user’s Safari Reading List.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, visionOS 1.0+

```swift
class SSReadingList
```

## Topics

### Getting the Reading List Singleton Object

- [`default()`](ssreadinglist/default().md) — Returns the Safari Reading List singleton object.

### Checking Whether a URL is Supported by Reading List

- [`supportsURL(_:)`](ssreadinglist/supportsurl(__)~d86eb7.md) — Determines whether a URL can be added to the Reading List.

### Adding an Item to the Reading List

- [`addItem(with:title:previewText:)`](ssreadinglist/additem(with_title_previewtext_)~f710f4.md) — Adds an item to the Reading List.

### Constants

- [Reading List Error Domain](reading-list-error-domain.md) — The domain used for Reading List errors.
- [`SSReadingListError.Code`](ssreadinglisterror/code.md) — Messages that describe a Safari Reading List error.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Safari Reading List

- [`SSReadingListErrorDomain`](ssreadinglisterrordomain.md) — The domain for Safari Reading List errors.
- [`SSReadingListError.Code`](ssreadinglisterror/code.md) — Messages that describe a Safari Reading List error.
- [`SSReadingListError`](ssreadinglisterror.md) — A Safari Reading List error.
