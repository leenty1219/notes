---
title: "AVTimedMetadataGroup"
path: /documentation/avfoundation/avtimedmetadatagroup
url: https://developer.apple.com/documentation/avfoundation/avtimedmetadatagroup
kind: class
module: AVFoundation
platforms: "iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# AVTimedMetadataGroup

*Class*

A collection of metadata items that are valid for use during a specific time range.

**Availability:** iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
class AVTimedMetadataGroup
```

## Mentioned in

- [Presenting chapter markers](presenting-chapter-markers.md)

## Overview

For example, `AVTimedMetadataGroups` are used to represent chapters, optionally containing metadata items for chapter titles and chapter images.

## Topics

### Creating a timed metadata group

- [`init(sampleBuffer:)`](avtimedmetadatagroup/init(samplebuffer_)-6atlv~246420.md) — Creates a timed metadata group with a sample buffer.
- [`init(items:timeRange:)`](avtimedmetadatagroup/init(items_timerange_)~86eb86.md) — Creates a timed metadata group initialized with the given metadata items.
- [`init(sampleBuffer:)`](avtimedmetadatagroup/init(samplebuffer_)-bjuo~aaa529.md) *(deprecated)*

### Accessing group attributes

- [`items`](avtimedmetadatagroup/items.md) — An array of metadata items in the timed metadata group.
- [`timeRange`](avtimedmetadatagroup/timerange.md) — The time range for the timed metadata.

### Creating a format description

- [`copyFormatDescription()`](avtimedmetadatagroup/copyformatdescription().md) — Creates a format description based on the receiver’s items.

## Relationships

### Inherits From

- [`AVMetadataGroup`](avmetadatagroup.md) — A collection of metadata items associated with a timeline segment.

### Inherited By

- [`AVMutableTimedMetadataGroup`](avmutabletimedmetadatagroup.md) — A mutable collection of metadata items that are valid for use during a specific time range.

### Conforms To

- [`AVAssetReaderOutput.SupportedPayload`](avassetreaderoutput/supportedpayload.md)
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSMutableCopying`](../foundation/nsmutablecopying.md) — A protocol that mutable objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Timed metadata

- [Presenting chapter markers](presenting-chapter-markers.md) — Add chapter markers to enable users to quickly navigate your content.
- [`AVMetadataGroup`](avmetadatagroup.md) — A collection of metadata items associated with a timeline segment.
- [`AVMutableTimedMetadataGroup`](avmutabletimedmetadatagroup.md) — A mutable collection of metadata items that are valid for use during a specific time range.
- [`AVDateRangeMetadataGroup`](avdaterangemetadatagroup.md) — A collection of metadata items that are valid for use within a specific date range.
- [`AVMutableDateRangeMetadataGroup`](avmutabledaterangemetadatagroup.md) — A mutable collection of metadata items that are valid for use within a specific range of dates.
- [`AVPlayerItemMediaDataCollector`](avplayeritemmediadatacollector.md) — The abstract base for media data collectors.
- [`AVPlayerItemMetadataCollector`](avplayeritemmetadatacollector.md) — An object used to capture the date range metadata defined for an HTTP Live Streaming asset.
