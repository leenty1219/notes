---
title: "AVDateRangeMetadataGroup"
path: /documentation/avfoundation/avdaterangemetadatagroup
url: https://developer.apple.com/documentation/avfoundation/avdaterangemetadatagroup
kind: class
module: AVFoundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# AVDateRangeMetadataGroup

*Class*

A collection of metadata items that are valid for use within a specific date range.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class AVDateRangeMetadataGroup
```

## Topics

### Creating a date range group

- [`init(items:start:end:)`](avdaterangemetadatagroup/init(items_start_end_)~55c891.md) — Initializes an instance of `AVDateRangeMetadataGroup` with a collection of metadata items.

### Accessing the metadata

- [`items`](avdaterangemetadatagroup/items.md) — An array of associated metadata items.

### Accessing the date range

- [`startDate`](avdaterangemetadatagroup/startdate.md) — The start date for the metadata date range group.
- [`endDate`](avdaterangemetadatagroup/enddate.md) — The end date for the metadata date range group.

### Initializers

- [`init(items:startDate:endDate:)`](avdaterangemetadatagroup/init(items_startdate_enddate_)~703712.md)

## Relationships

### Inherits From

- [`AVMetadataGroup`](avmetadatagroup.md) — A collection of metadata items associated with a timeline segment.

### Inherited By

- [`AVMutableDateRangeMetadataGroup`](avmutabledaterangemetadatagroup.md) — A mutable collection of metadata items that are valid for use within a specific range of dates.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSMutableCopying`](../foundation/nsmutablecopying.md) — A protocol that mutable objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Timed metadata

- [Presenting chapter markers](presenting-chapter-markers.md) — Add chapter markers to enable users to quickly navigate your content.
- [`AVMetadataGroup`](avmetadatagroup.md) — A collection of metadata items associated with a timeline segment.
- [`AVTimedMetadataGroup`](avtimedmetadatagroup.md) — A collection of metadata items that are valid for use during a specific time range.
- [`AVMutableTimedMetadataGroup`](avmutabletimedmetadatagroup.md) — A mutable collection of metadata items that are valid for use during a specific time range.
- [`AVMutableDateRangeMetadataGroup`](avmutabledaterangemetadatagroup.md) — A mutable collection of metadata items that are valid for use within a specific range of dates.
- [`AVPlayerItemMediaDataCollector`](avplayeritemmediadatacollector.md) — The abstract base for media data collectors.
- [`AVPlayerItemMetadataCollector`](avplayeritemmetadatacollector.md) — An object used to capture the date range metadata defined for an HTTP Live Streaming asset.
