---
title: "AVCaptureOutput.DataDroppedReason"
path: /documentation/avfoundation/avcaptureoutput/datadroppedreason
url: https://developer.apple.com/documentation/avfoundation/avcaptureoutput/datadroppedreason
kind: enum
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+, visionOS 1.0+"
---

# AVCaptureOutput.DataDroppedReason

*Enumeration*

Constants that define reasons for why the system dropped a frame.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+, visionOS 1.0+

```swift
enum DataDroppedReason
```

## Topics

### Reasons

- [`AVCaptureOutput.DataDroppedReason.none`](datadroppedreason/none.md) — The system didn’t drop data.
- [`AVCaptureOutput.DataDroppedReason.lateData`](datadroppedreason/latedata.md) — The system dropped data because you’ve configured capture output to drop data when delegate queue is in a blocked state, and there’s data to deliver.
- [`AVCaptureOutput.DataDroppedReason.outOfBuffers`](datadroppedreason/outofbuffers.md) — The system dropped data because the capture output exhausted its internal pool of memory buffers.
- [`AVCaptureOutput.DataDroppedReason.discontinuity`](datadroppedreason/discontinuity.md) — The system dropped data because the device providing data experienced a discontinuity, and the output lost an unknown number of data objects.

### Initializers

- [`init(rawValue:)`](datadroppedreason/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing connections

- [`connections`](connections.md) — The capture output object’s connections.
- [`connection(with:)`](connection(with_)~df0c70.md) — Returns the first connection with an input port of a specified media type.
