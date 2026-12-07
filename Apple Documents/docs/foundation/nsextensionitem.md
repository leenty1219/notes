---
title: "NSExtensionItem"
path: /documentation/foundation/nsextensionitem
url: https://developer.apple.com/documentation/foundation/nsextensionitem
kind: class
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSExtensionItem

*Class*

An immutable collection of values representing different aspects of an item for an extension to act upon.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSExtensionItem
```

## Topics

### Identifying the Item

- [`attributedTitle`](nsextensionitem/attributedtitle.md) — An optional title for the item.
- [`userInfo`](nsextensionitem/userinfo.md) — An optional dictionary of keys and values corresponding to the extension item’s properties.

### Item Contents

- [`attachments`](nsextensionitem/attachments.md) — An optional array of media data associated with the extension item.
- [`attributedContentText`](nsextensionitem/attributedcontenttext.md) — An optional string describing the extension item content.

### Constants

- [Property Keys](property-keys.md) — These keys correspond to the extension item properties and are specified in the extension’s `Info.plist`.
- [UTI Subtypes for Data Detector Types](uti-subtypes-for-data-detector-types.md) — These constants represent sub-Uniform Type Identifier of `com.apple.structured-text`

### Initializers

- [`init(coder:)`](nsextensionitem/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Attachments

- [`NSItemProvider`](nsitemprovider.md) — An item provider for conveying data or a file between processes during drag-and-drop or copy-and-paste activities, or from a host app to an app extension.
- [Add Functionality to Finder with Action Extensions](../appkit/add-functionality-to-finder-with-action-extensions.md) — Implement Action Extensions to provide quick access to commonly used features of your app.
