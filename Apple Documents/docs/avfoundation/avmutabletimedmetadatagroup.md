---
title: "AVMutableTimedMetadataGroup"
path: /documentation/avfoundation/avmutabletimedmetadatagroup
url: https://developer.apple.com/documentation/avfoundation/avmutabletimedmetadatagroup
kind: class
module: AVFoundation
platforms: "iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# AVMutableTimedMetadataGroup

*Class*

A mutable collection of metadata items that are valid for use during a specific time range.

**Availability:** iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
class AVMutableTimedMetadataGroup
```

## Topics

### Configuring the group

- [`items`](avmutabletimedmetadatagroup/items.md) — An array of metadata items in the timed metadata group.
- [`timeRange`](avmutabletimedmetadatagroup/timerange.md) — The time range of the timed metadata.

## Relationships

### Inherits From

- [`AVTimedMetadataGroup`](avtimedmetadatagroup.md) — A collection of metadata items that are valid for use during a specific time range.

### Conforms To

- [`AVAssetReaderOutput.SupportedPayload`](avassetreaderoutput/supportedpayload.md)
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
- [`AVDateRangeMetadataGroup`](avdaterangemetadatagroup.md) — A collection of metadata items that are valid for use within a specific date range.
- [`AVMutableDateRangeMetadataGroup`](avmutabledaterangemetadatagroup.md) — A mutable collection of metadata items that are valid for use within a specific range of dates.
- [`AVPlayerItemMediaDataCollector`](avplayeritemmediadatacollector.md) — The abstract base for media data collectors.
- [`AVPlayerItemMetadataCollector`](avplayeritemmetadatacollector.md) — An object used to capture the date range metadata defined for an HTTP Live Streaming asset.
