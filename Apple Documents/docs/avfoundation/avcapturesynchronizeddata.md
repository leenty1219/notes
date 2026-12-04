---
title: "AVCaptureSynchronizedData"
path: /documentation/avfoundation/avcapturesynchronizeddata
url: https://developer.apple.com/documentation/avfoundation/avcapturesynchronizeddata
kind: class
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# AVCaptureSynchronizedData

*Class*

The abstract superclass for media samples collected using synchronized capture.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
class AVCaptureSynchronizedData
```

## Topics

### Correlating synchronized data

- [`timestamp`](avcapturesynchronizeddata/timestamp.md) — The time at which this synchronized data was captured.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`AVCaptureSynchronizedDepthData`](avcapturesynchronizeddepthdata.md) — A container for scene depth information collected using synchronized capture.
- [`AVCaptureSynchronizedMetadataObjectData`](avcapturesynchronizedmetadataobjectdata.md) — A container for metadata objects collected using synchronized capture.
- [`AVCaptureSynchronizedSampleBufferData`](avcapturesynchronizedsamplebufferdata.md) — A container for video or audio samples collected using synchronized capture.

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
- [`AVCaptureSynchronizedMetadataObjectData`](avcapturesynchronizedmetadataobjectdata.md) — A container for metadata objects collected using synchronized capture.
- [`AVCaptureSynchronizedDepthData`](avcapturesynchronizeddepthdata.md) — A container for scene depth information collected using synchronized capture.
