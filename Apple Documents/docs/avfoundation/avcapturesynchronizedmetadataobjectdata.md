---
title: "AVCaptureSynchronizedMetadataObjectData"
path: /documentation/avfoundation/avcapturesynchronizedmetadataobjectdata
url: https://developer.apple.com/documentation/avfoundation/avcapturesynchronizedmetadataobjectdata
kind: class
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# AVCaptureSynchronizedMetadataObjectData

*Class*

A container for metadata objects collected using synchronized capture.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
class AVCaptureSynchronizedMetadataObjectData
```

## Topics

### Accessing synchronized data

- [`metadataObjects`](avcapturesynchronizedmetadataobjectdata/metadataobjects.md) — The list of metadata objects captured at this synchronization timestamp.

## Relationships

### Inherits From

- [`AVCaptureSynchronizedData`](avcapturesynchronizeddata.md) — The abstract superclass for media samples collected using synchronized capture.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Synchronized capture

- [`AVCaptureDataOutputSynchronizer`](avcapturedataoutputsynchronizer.md) — An object that coordinates time-matched delivery of data from multiple capture outputs.
- [`AVCaptureSynchronizedDataCollection`](avcapturesynchronizeddatacollection.md) — A set of data samples collected simultaneously from multiple capture outputs.
- [`AVCaptureSynchronizedSampleBufferData`](avcapturesynchronizedsamplebufferdata.md) — A container for video or audio samples collected using synchronized capture.
- [`AVCaptureSynchronizedDepthData`](avcapturesynchronizeddepthdata.md) — A container for scene depth information collected using synchronized capture.
- [`AVCaptureSynchronizedData`](avcapturesynchronizeddata.md) — The abstract superclass for media samples collected using synchronized capture.
