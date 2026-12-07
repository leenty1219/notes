---
title: "AVMetadataGroup"
path: /documentation/avfoundation/avmetadatagroup
url: https://developer.apple.com/documentation/avfoundation/avmetadatagroup
kind: class
module: AVFoundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# AVMetadataGroup

*Class*

A collection of metadata items associated with a timeline segment.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class AVMetadataGroup
```

## Topics

### Inspecting the metadata group

- [`items`](avmetadatagroup/items.md) — The array of metadata items associated with the metadata group.
- [`uniqueID`](avmetadatagroup/uniqueid.md) — The unique identifier for the metadata group.
- [`classifyingLabel`](avmetadatagroup/classifyinglabel.md) — The classifying label associated with the metadata group.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`AVDateRangeMetadataGroup`](avdaterangemetadatagroup.md) — A collection of metadata items that are valid for use within a specific date range.
- [`AVTimedMetadataGroup`](avtimedmetadatagroup.md) — A collection of metadata items that are valid for use during a specific time range.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Timed metadata

- [Presenting chapter markers](presenting-chapter-markers.md) — Add chapter markers to enable users to quickly navigate your content.
- [`AVTimedMetadataGroup`](avtimedmetadatagroup.md) — A collection of metadata items that are valid for use during a specific time range.
- [`AVMutableTimedMetadataGroup`](avmutabletimedmetadatagroup.md) — A mutable collection of metadata items that are valid for use during a specific time range.
- [`AVDateRangeMetadataGroup`](avdaterangemetadatagroup.md) — A collection of metadata items that are valid for use within a specific date range.
- [`AVMutableDateRangeMetadataGroup`](avmutabledaterangemetadatagroup.md) — A mutable collection of metadata items that are valid for use within a specific range of dates.
- [`AVPlayerItemMediaDataCollector`](avplayeritemmediadatacollector.md) — The abstract base for media data collectors.
- [`AVPlayerItemMetadataCollector`](avplayeritemmetadatacollector.md) — An object used to capture the date range metadata defined for an HTTP Live Streaming asset.
