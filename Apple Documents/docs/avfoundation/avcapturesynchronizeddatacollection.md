---
title: "AVCaptureSynchronizedDataCollection"
path: /documentation/avfoundation/avcapturesynchronizeddatacollection
url: https://developer.apple.com/documentation/avfoundation/avcapturesynchronizeddatacollection
kind: class
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# AVCaptureSynchronizedDataCollection

*Class*

A set of data samples collected simultaneously from multiple capture outputs.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
class AVCaptureSynchronizedDataCollection
```

## Topics

### Accessing synchronized data

- [`count`](avcapturesynchronizeddatacollection/count.md) — The number of synchronized data objects in the collection.
- [`synchronizedData(for:)`](avcapturesynchronizeddatacollection/synchronizeddata(for_)~f7f4e9.md) — Returns synchronized data captured by the specified capture output.
- [`subscript(_:)`](avcapturesynchronizeddatacollection/subscript(__)~a99b68.md) — Returns data captured by the specified capture output, using subscript syntax.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSFastEnumeration`](../foundation/nsfastenumeration.md) — A protocol that objects adopt to support fast enumeration.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sequence`](../swift/sequence.md) — A type that provides sequential, iterated access to its elements.

## See Also

### Synchronized capture

- [`AVCaptureDataOutputSynchronizer`](avcapturedataoutputsynchronizer.md) — An object that coordinates time-matched delivery of data from multiple capture outputs.
- [`AVCaptureSynchronizedSampleBufferData`](avcapturesynchronizedsamplebufferdata.md) — A container for video or audio samples collected using synchronized capture.
- [`AVCaptureSynchronizedMetadataObjectData`](avcapturesynchronizedmetadataobjectdata.md) — A container for metadata objects collected using synchronized capture.
- [`AVCaptureSynchronizedDepthData`](avcapturesynchronizeddepthdata.md) — A container for scene depth information collected using synchronized capture.
- [`AVCaptureSynchronizedData`](avcapturesynchronizeddata.md) — The abstract superclass for media samples collected using synchronized capture.
