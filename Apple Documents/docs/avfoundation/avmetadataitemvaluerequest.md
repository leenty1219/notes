---
title: "AVMetadataItemValueRequest"
path: /documentation/avfoundation/avmetadataitemvaluerequest
url: https://developer.apple.com/documentation/avfoundation/avmetadataitemvaluerequest
kind: class
module: AVFoundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# AVMetadataItemValueRequest

*Class*

An object that responds to a request to load the value of a metadata item.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class AVMetadataItemValueRequest
```

## Topics

### Handling the response

- [`respond(value:)`](avmetadataitemvaluerequest/respond(value_)~28d3b5.md) — Returns the metadata item’s value.
- [`respond(error:)`](avmetadataitemvaluerequest/respond(error_)~8b46c8.md) — Returns an error when the system fails to load the value.
- [`metadataItem`](avmetadataitemvaluerequest/metadataitem.md) — The metadata item to request a value for.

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

### Creating a metadata item

- [`init(propertiesOfMetadataItem:valueLoadingHandler:)`](avmetadataitem/init(propertiesofmetadataitem_valueloadinghandler_)~1b1f53.md) — Creates a metadata item whose value loads on an on-demand basis only.
