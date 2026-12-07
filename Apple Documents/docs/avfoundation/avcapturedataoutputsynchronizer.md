---
title: "AVCaptureDataOutputSynchronizer"
path: /documentation/avfoundation/avcapturedataoutputsynchronizer
url: https://developer.apple.com/documentation/avfoundation/avcapturedataoutputsynchronizer
kind: class
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# AVCaptureDataOutputSynchronizer

*Class*

An object that coordinates time-matched delivery of data from multiple capture outputs.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
class AVCaptureDataOutputSynchronizer
```

## Overview

Use this class when you need to capture media from multiple capture outputs and want to receive all data samples from the same timestamp in a single delegate callback.

For example, when you use an [`AVCaptureDataOutputSynchronizer`](avcapturedataoutputsynchronizer.md) object to coordinate the output of [`AVCaptureVideoDataOutput`](avcapturevideodataoutput.md) and [`AVCaptureDepthDataOutput`](avcapturedepthdataoutput.md) objects, you can easily match each captured video frame to depth information captured at the same moment.

## Topics

### Configuring synchronized capture

- [`init(dataOutputs:)`](avcapturedataoutputsynchronizer/init(dataoutputs_)~bfdf27.md) — Creates a capture output synchronizer for the specified capture outputs.
- [`dataOutputs`](avcapturedataoutputsynchronizer/dataoutputs.md) — The list of data outputs governed by this data output synchronizer.

### Receiving synchronized capture data

- [`setDelegate(_:queue:)`](avcapturedataoutputsynchronizer/setdelegate(__queue_)~ff6015.md) — Designates a delegate object to receive synchronized data and a dispatch queue for delivering that data.
- [`delegate`](avcapturedataoutputsynchronizer/delegate.md) — A delegate object that receives synchronized capture data.
- [`delegateCallbackQueue`](avcapturedataoutputsynchronizer/delegatecallbackqueue.md) — A dispatch queue for delivering synchronized capture data.
- [`AVCaptureDataOutputSynchronizerDelegate`](avcapturedataoutputsynchronizerdelegate.md) — Methods for receiving captured data from multiple capture outputs synchronized to the same timestamp.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Synchronized capture

- [`AVCaptureSynchronizedDataCollection`](avcapturesynchronizeddatacollection.md) — A set of data samples collected simultaneously from multiple capture outputs.
- [`AVCaptureSynchronizedSampleBufferData`](avcapturesynchronizedsamplebufferdata.md) — A container for video or audio samples collected using synchronized capture.
- [`AVCaptureSynchronizedMetadataObjectData`](avcapturesynchronizedmetadataobjectdata.md) — A container for metadata objects collected using synchronized capture.
- [`AVCaptureSynchronizedDepthData`](avcapturesynchronizeddepthdata.md) — A container for scene depth information collected using synchronized capture.
- [`AVCaptureSynchronizedData`](avcapturesynchronizeddata.md) — The abstract superclass for media samples collected using synchronized capture.
