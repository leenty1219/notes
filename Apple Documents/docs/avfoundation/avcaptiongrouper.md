---
title: "AVCaptionGrouper"
path: /documentation/avfoundation/avcaptiongrouper
url: https://developer.apple.com/documentation/avfoundation/avcaptiongrouper
kind: class
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# AVCaptionGrouper

*Class*

An object that analyzes the temporal overlaps of caption objects to create caption groups for each span of concurrent captions.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
class AVCaptionGrouper
```

## Topics

### Adding captions

- [`add(_:)`](avcaptiongrouper/add(__)~29d7c7.md) — Adds a caption to the pending group.

### Generating captions groups

- [`flushAddedCaptions(upTo:)`](avcaptiongrouper/flushaddedcaptions(upto_)~08bab0.md) — Creates caption groups for the captions you enqueue up to the time.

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

### Groups

- [`AVCaptionGroup`](avcaptiongroup.md) — An object that represents zero or more captions that intersect in time.
