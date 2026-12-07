---
title: "AVCaptureOutput"
path: /documentation/avfoundation/avcaptureoutput
url: https://developer.apple.com/documentation/avfoundation/avcaptureoutput
kind: class
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+"
---

# AVCaptureOutput

*Class*

An abstract superclass for objects that provide media output destinations for a capture session.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+

```swift
class AVCaptureOutput
```

## Mentioned in

- [Setting up a capture session](setting-up-a-capture-session.md)

## Overview

This class provides an abstract interface to connect capture output destinations, such as files and streams, to a capture session.

A capture output can have multiple connections, one for each stream of media that it receives from a capture input. A capture output doesn’t have any connections when you create it. When you add it to a capture session, the session automatically forms connections between compatible inputs and outputs.

## Topics

### Accessing connections

- [`connections`](avcaptureoutput/connections.md) — The capture output object’s connections.
- [`connection(with:)`](avcaptureoutput/connection(with_)~df0c70.md) — Returns the first connection with an input port of a specified media type.
- [`AVCaptureOutput.DataDroppedReason`](avcaptureoutput/datadroppedreason.md) — Constants that define reasons for why the system dropped a frame.

### Managing deferred start

- [`isDeferredStartEnabled`](avcaptureoutput/isdeferredstartenabled.md) — A Boolean value that indicates whether to defer starting this capture output.
- [`isDeferredStartSupported`](avcaptureoutput/isdeferredstartsupported.md) — A `BOOL` value that indicates whether the output supports deferred start.

### Converting between coordinate systems

- [`transformedMetadataObject(for:connection:)`](avcaptureoutput/transformedmetadataobject(for_connection_)~d308eb.md) — Converts a metadata object’s visual properties to layer coordinates.
- [`metadataOutputRectConverted(fromOutputRect:)`](avcaptureoutput/metadataoutputrectconverted(fromoutputrect_)~3b4ce1.md) — Converts a rectangle in the capture output object’s coordinate system to one in the coordinate system used for metadata outputs.
- [`outputRectConverted(fromMetadataOutputRect:)`](avcaptureoutput/outputrectconverted(frommetadataoutputrect_)~4709cf.md) — Converts a rectangle in the coordinate system used for metadata outputs to one in the capture output object’s coordinate system.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`AVCaptureAudioDataOutput`](avcaptureaudiodataoutput.md) — A capture output that records audio and provides access to audio sample buffers as they are recorded.
- [`AVCaptureAudioPreviewOutput`](avcaptureaudiopreviewoutput.md) — A capture output that provides a preview of the captured audio.
- [`AVCaptureBroadcastVideoOutput`](avcapturebroadcastvideooutput.md) — [`AVCaptureBroadcastVideoOutput`](avcapturebroadcastvideooutput.md) is a subclass of [`AVCaptureOutput`](avcaptureoutput.md) that delivers broadcast-quality video and ancillary data through the device’s DisplayPort hardware interface (US...
- [`AVCaptureDepthDataOutput`](avcapturedepthdataoutput.md) — A capture output that records scene depth information on compatible camera devices.
- [`AVCaptureFileOutput`](avcapturefileoutput.md) — The abstract superclass for capture outputs that can record captured data to a file.
- [`AVCaptureMetadataOutput`](avcapturemetadataoutput.md) — A capture output for processing timed metadata produced by a capture session.
- [`AVCapturePhotoOutput`](avcapturephotooutput.md) — A capture output for still image, Live Photos, and other photography workflows.
- [`AVCaptureStillImageOutput`](avcapturestillimageoutput.md) — A capture output for capturing still photos. *(deprecated)*
- [`AVCaptureVideoDataOutput`](avcapturevideodataoutput.md) — A capture output that records video and provides access to video frames for processing.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Capture sessions

- [Setting up a capture session](setting-up-a-capture-session.md) — Configure input devices, output media, preview views, and basic settings before capturing photos or video.
- [Accessing the camera while multitasking on iPad](../avkit/accessing-the-camera-while-multitasking-on-ipad.md) — Operate the camera in Split View, Slide Over, Picture in Picture, and Stage Manager modes.
- [AVCam: Building a camera app](avcam-building-a-camera-app.md) — Capture photos and record video using the front and rear iPhone and iPad cameras.
- [Building a responsive camera app that launches quickly](building-a-responsive-camera-app-that-launches-quickly.md) — Show a camera preview sooner by deferring capture output setup and postponing noncritical interface elements.
- [Capturing Cinematic video](capturing-cinematic-video.md) — Capture video with an adjustable depth of field and focus points.
- [Supporting Center Stage front camera in your iOS app](supporting-center-stage-front-camera-in-your-ios-app.md) — Enable Center Stage for photos and videos on the iPhone front camera.
- [AVMultiCamPiP: Capturing from Multiple Cameras](avmulticampip-capturing-from-multiple-cameras.md) — Simultaneously record the output from the front and back cameras into a single movie file by using a multi-camera capture session.
- [AVCamBarcode: detecting barcodes and faces](avcambarcode-detecting-barcodes-and-faces.md) — Identify machine readable codes or faces by using the camera.
- [Registering a camera capture accessory on iPhone Duo](registering-a-camera-capture-accessory-on-iphone-duo.md) — Provide content to the person in front of the camera by pairing it with your capture interface.
- [`AVCaptureSession`](avcapturesession.md) — An object that configures capture behavior and coordinates the flow of data from input devices to capture outputs.
- [`AVCaptureMultiCamSession`](avcapturemulticamsession.md) — A capture session that supports simultaneous capture from multiple inputs of the same media type.
- [`AVCaptureInput`](avcaptureinput.md) — An abstract superclass for objects that provide input data to a capture session.
- [`AVCaptureConnection`](avcaptureconnection.md) — An object that represents a connection from a capture input to a capture output.
