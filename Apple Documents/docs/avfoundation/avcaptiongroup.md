---
title: "AVCaptionGroup"
path: /documentation/avfoundation/avcaptiongroup
url: https://developer.apple.com/documentation/avfoundation/avcaptiongroup
kind: class
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# AVCaptionGroup

*Class*

An object that represents zero or more captions that intersect in time.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
class AVCaptionGroup
```

## Topics

### Creating a caption group

- [`init(timeRange:)`](avcaptiongroup/init(timerange_)~25e76c.md) — Creates a caption group with a time range.
- [`init(captions:timeRange:)`](avcaptiongroup/init(captions_timerange_)~5303da.md) — Creates a caption group with captions and a time range.

### Inspecting the caption group

- [`captions`](avcaptiongroup/captions.md) — The captions associated with the caption group.
- [`timeRange`](avcaptiongroup/timerange.md) — The time range of the caption group.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`AVAssetReaderOutput.SupportedPayload`](avassetreaderoutput/supportedpayload.md)
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Groups

- [`AVCaptionGrouper`](avcaptiongrouper.md) — An object that analyzes the temporal overlaps of caption objects to create caption groups for each span of concurrent captions.
