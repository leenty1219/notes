---
title: "AVMetricDownloadSummaryEvent"
path: /documentation/avfoundation/avmetricdownloadsummaryevent
url: https://developer.apple.com/documentation/avfoundation/avmetricdownloadsummaryevent
kind: class
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# AVMetricDownloadSummaryEvent

*Class*

Represents a summary metric event with aggregated metrics for the entire download task.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
class AVMetricDownloadSummaryEvent
```

## Overview

Subclasses of this type that are used from Swift must fulfill the requirements of a Sendable type.

## Topics

### Inspecting the download summary

- [`downloadDuration`](avmetricdownloadsummaryevent/downloadduration.md) — Returns the total duration of the download in seconds.
- [`bytesDownloadedCount`](avmetricdownloadsummaryevent/bytesdownloadedcount.md) — Returns the total number of bytes downloaded by the download task.
- [`mediaResourceRequestCount`](avmetricdownloadsummaryevent/mediaresourcerequestcount.md) — Returns the total number of media requests performed by the download task. This includes playlist requests, media segment requests, and content key requests.
- [`recoverableErrorCount`](avmetricdownloadsummaryevent/recoverableerrorcount.md) — Returns the total count of recoverable errors encountered during the download. If no errors were encountered, returns 0.
- [`variants`](avmetricdownloadsummaryevent/variants.md) — Returns the variants that were downloaded.
- [`errorEvent`](avmetricdownloadsummaryevent/errorevent.md) — Returns the error event if any. If no value is available, returns nil.

## Relationships

### Inherits From

- [`AVMetricEvent`](avmetricevent.md) — A base class that represents a metric event.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Summary

- [`AVMetricPlayerItemPlaybackSummaryEvent`](avmetricplayeritemplaybacksummaryevent.md) — An event that represents the combined metrics for the entire playback session.
