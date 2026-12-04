---
title: "AVCaptureBroadcastVideoOutput"
path: /documentation/avfoundation/avcapturebroadcastvideooutput
url: https://developer.apple.com/documentation/avfoundation/avcapturebroadcastvideooutput
kind: class
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+"
---

# AVCaptureBroadcastVideoOutput

*Class*

[`AVCaptureBroadcastVideoOutput`](avcapturebroadcastvideooutput.md) is a subclass of [`AVCaptureOutput`](avcaptureoutput.md) that delivers broadcast-quality video and ancillary data through the device’s DisplayPort hardware interface (USB-C DP Alt Mode)

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+

```swift
class AVCaptureBroadcastVideoOutput
```

## Overview

Not all [`AVCaptureDevice.Format`](avcapturedevice/format.md) instances support [`AVCaptureBroadcastVideoOutput`](avcapturebroadcastvideooutput.md). Before adding this output to a session, check the device format’s `AVCaptureDeviceFormat.unsupportedCaptureOutputClasses` property to verify that [`AVCaptureBroadcastVideoOutput`](avcapturebroadcastvideooutput.md) is not listed. If the current format does not support broadcast video output, the connection will be marked inactive and no samples will be delivered.

## Topics

### Creating a broadcast video output

- [`init()`](avcapturebroadcastvideooutput/init().md)

### Managing the Output

- [`delegate`](avcapturebroadcastvideooutput/delegate.md) — The receiver’s delegate.
- [`delegateCallbackQueue`](avcapturebroadcastvideooutput/delegatecallbackqueue.md) — The dispatch queue on which all [`AVCaptureBroadcastVideoOutputDelegate`](avcapturebroadcastvideooutputdelegate.md) methods will be called.
- [`setDelegate(_:queue:)`](avcapturebroadcastvideooutput/setdelegate(__queue_)~ff6015.md) — Sets the receiver’s delegate and the dispatch queue on which the delegate will be called.

### Managing Video Output

- [`videoSettings`](avcapturebroadcastvideooutput/videosettings.md) — The current video output settings for the broadcast video output.
- [`maxBufferedFrameCount`](avcapturebroadcastvideooutput/maxbufferedframecount.md) — This represents the maximum count of buffered frames. By default the value is 0, which means late frames are immediately dropped to maintain minimal latency.
- [`maxSupportedBufferedFrameCount`](avcapturebroadcastvideooutput/maxsupportedbufferedframecount.md) — The maximum value supported for maxBufferedFrameCount.
- [`resetFrameBuffer()`](avcapturebroadcastvideooutput/resetframebuffer().md) — Tells the broadcast video output to reset the frame buffer and drop all currently buffered frames.
- [`droppedFrameReplacementPolicy`](avcapturebroadcastvideooutput/droppedframereplacementpolicy-swift.property.md) — The strategy used to replace dropped video frames.

### Dropped Frame Replacement

- [`AVCaptureBroadcastVideoOutput.DroppedFrameReplacementPolicy`](avcapturebroadcastvideooutput/droppedframereplacementpolicy-swift.enum.md) — Constants indicating the replacement policy when a video frame is dropped.

### Instance Properties

- [`ancillaryDataEncoder`](avcapturebroadcastvideooutput/ancillarydataencoder.md) — The AVCaptureAncillaryDataEncoder that sends per-frame lens/camera/user-defined acquisition data along with the video buffer.

### Type Methods

- [`new()`](avcapturebroadcastvideooutput/new().md)

## Relationships

### Inherits From

- [`AVCaptureOutput`](avcaptureoutput.md) — An abstract superclass for objects that provide media output destinations for a capture session.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Related Documentation

- [`AVCaptureBroadcastVideoOutputDelegate`](avcapturebroadcastvideooutputdelegate.md) — Protocol for receiving broadcast video output events and data.

### Broadcast video output

- [`AVCaptureBroadcastVideoOutputDelegate`](avcapturebroadcastvideooutputdelegate.md) — Protocol for receiving broadcast video output events and data.
- [`AVCaptureAncillaryDataEncoder`](avcaptureancillarydataencoder.md)
- [`AVCaptureAncillaryDataUserKey`](avcaptureancillarydatauserkey.md) — Clients may use an AVCaptureAncillaryDataUserKey to inspect the [`currentUserDefinedAncillaryData`](avcaptureancillarydataencoder/currentuserdefinedancillarydata.md).
