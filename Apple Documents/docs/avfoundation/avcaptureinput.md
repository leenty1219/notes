---
title: "AVCaptureInput"
path: /documentation/avfoundation/avcaptureinput
url: https://developer.apple.com/documentation/avfoundation/avcaptureinput
kind: class
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+"
---

# AVCaptureInput

*Class*

An abstract superclass for objects that provide input data to a capture session.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+

```swift
class AVCaptureInput
```

## Mentioned in

- [Setting up a capture session](setting-up-a-capture-session.md)

## Overview

You create concrete instances of this class, such as [`AVCaptureDeviceInput`](avcapturedeviceinput.md), to add inputs to a capture session. An input provides one or more streams of media data. For example, input devices can provide both audio and video data. The framework represents each media stream that an input provides as an [`AVCaptureInput.Port`](avcaptureinput/port.md) object.

A capture makes connections between capture inputs and capture outputs using a [`AVCaptureConnection`](avcaptureconnection.md) object. The connection defines the mapping between a set of port objects and an [`AVCaptureOutput`](avcaptureoutput.md).

## Topics

### Accessing ports

- [`ports`](avcaptureinput/ports.md) — The ports available on a capture input.
- [`AVCaptureInput.Port`](avcaptureinput/port.md) — An object that represents a stream of data that a capture input provides.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`AVCaptureDeviceInput`](avcapturedeviceinput.md) — An object that provides media input from a capture device to a capture session.
- [`AVCaptureMetadataInput`](avcapturemetadatainput.md) — A capture input for providing timed metadata to a capture session.
- [`AVCaptureScreenInput`](avcapturescreeninput.md) — A capture input for recording from a screen in macOS.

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
- [`AVCaptureOutput`](avcaptureoutput.md) — An abstract superclass for objects that provide media output destinations for a capture session.
- [`AVCaptureConnection`](avcaptureconnection.md) — An object that represents a connection from a capture input to a capture output.
