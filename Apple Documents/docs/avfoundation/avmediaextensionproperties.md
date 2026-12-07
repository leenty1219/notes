---
title: "AVMediaExtensionProperties"
path: /documentation/avfoundation/avmediaextensionproperties
url: https://developer.apple.com/documentation/avfoundation/avmediaextensionproperties
kind: class
module: AVFoundation
platforms: "macOS 15.0+"
---

# AVMediaExtensionProperties

*Class*

An object that describes a Media Extension.

**Availability:** macOS 15.0+

```swift
class AVMediaExtensionProperties
```

## Topics

### Inspecting the extension

- [`extensionName`](avmediaextensionproperties/extensionname.md) — The name of the Media Extension.
- [`containingBundleName`](avmediaextensionproperties/containingbundlename.md) — The name of the containing app bundle.
- [`extensionIdentifier`](avmediaextensionproperties/extensionidentifier.md)
- [`extensionURL`](avmediaextensionproperties/extensionurl.md) — The file URL of the Media Extension bundle.
- [`containingBundleURL`](avmediaextensionproperties/containingbundleurl.md) — The file URL of the host application for the Media Extension.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing Media Extension properties

- [`mediaExtensionProperties`](avurlasset/mediaextensionproperties.md) — The properties of the media extension format reader that decodes the asset.
