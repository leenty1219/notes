---
title: "CMSampleTimingInfo"
path: /documentation/coremedia/cmsampletiminginfo
url: https://developer.apple.com/documentation/coremedia/cmsampletiminginfo
kind: struct
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSampleTimingInfo

*Structure*

A collection of timing information for a sample in a sample buffer.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct CMSampleTimingInfo
```

## Overview

A single `CMSampleTimingInfo` struct can describe every individual sample in a `CMSampleBuffer`, if the samples all have the same duration and are in presentation order with no gaps.

## Topics

### Constants

- [`invalid`](cmsampletiminginfo/invalid.md)

### Initializers

- [`init()`](cmsampletiminginfo/init().md)
- [`init(duration:presentationTimeStamp:decodeTimeStamp:)`](cmsampletiminginfo/init(duration_presentationtimestamp_decodetimestamp_)~efd628.md)

### Properties

- [`decodeTimeStamp`](cmsampletiminginfo/decodetimestamp.md) — The time at which the sample will be decoded.
- [`duration`](cmsampletiminginfo/duration.md) — The duration of the sample.
- [`presentationTimeStamp`](cmsampletiminginfo/presentationtimestamp.md) — The time at which the sample will be presented.

### Operators

- [`!=(_:_:)`](cmsampletiminginfo/!=(____)~9eeaf1.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Data Types

- [`CMSampleBuffer`](cmsamplebuffer.md) — A reference to a buffer of media data.
- [Sample Buffer Flags](sample-buffer-flags.md) — Flags that customize the behavior of framework operations.
- [`CMBuffer`](cmbuffer.md) — A reference to a buffer object.
- [`CMBufferGetSizeCallback`](cmbuffergetsizecallback.md) — A client callback that returns a size.
- [`CMItemIndex`](cmitemindex.md) — A datatype that represents an item index.
- [`CMItemCount`](cmitemcount.md) — A datatype that represents an item count.
- [`CMPersistentTrackID`](cmpersistenttrackid.md) — A datatype that represents a persistent track identifier.
- [`CMMuxedStreamType`](cmmuxedstreamtype.md) — A datatype that represents a muxed stream of data.
