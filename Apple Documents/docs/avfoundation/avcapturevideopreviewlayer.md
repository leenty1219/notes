---
title: "AVCaptureVideoPreviewLayer"
path: /documentation/avfoundation/avcapturevideopreviewlayer
url: https://developer.apple.com/documentation/avfoundation/avcapturevideopreviewlayer
kind: class
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# AVCaptureVideoPreviewLayer

*Class*

A Core Animation layer that displays video from a camera device.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
class AVCaptureVideoPreviewLayer
```

## Mentioned in

- [Setting up a capture session](setting-up-a-capture-session.md)

## Overview

Use this layer to provide a preview of the content the camera captures. A convenient way to use this class in iOS is to set it as the backing layer for a view as shown below.

```swift
class PreviewView: UIView {
    // Use a capture video preview layer as the view's backing layer.
    override class var layerClass: AnyClass {
        AVCaptureVideoPreviewLayer.self
    }
    
    var previewLayer: AVCaptureVideoPreviewLayer {
        layer as! AVCaptureVideoPreviewLayer
    }
    
    // Connect the layer to a capture session.
    var session: AVCaptureSession? {
        get { previewLayer.session }
        set { previewLayer.session = newValue }
    }
}
```

## Topics

### Creating a preview layer

- [`init(session:)`](avcapturevideopreviewlayer/init(session_)~dd7b5b.md) — Creates a layer to preview the visual output of a capture session.
- [`init(sessionWithNoConnection:)`](avcapturevideopreviewlayer/init(sessionwithnoconnection_)~fb697a.md) — Creates a layer to preview the visual output of a capture session, without making connections to eligible video inputs.

### Layer configuration

- [`isPreviewing`](avcapturevideopreviewlayer/ispreviewing.md) — A Boolean value that indicates whether the layer is rendering video frames from its source.
- [`videoGravity`](avcapturevideopreviewlayer/videogravity.md) — A value that indicates how the layer displays video content within its bounds.

### Configuring deferred start

- [`isDeferredStartSupported`](avcapturevideopreviewlayer/isdeferredstartsupported.md) — A `BOOL` value that indicates whether the preview layer supports deferred start.
- [`isDeferredStartEnabled`](avcapturevideopreviewlayer/isdeferredstartenabled.md) — A `BOOL` value that indicates whether to defer starting this preview layer.

### Session configuration

- [`session`](avcapturevideopreviewlayer/session.md) — A capture session with visual output to preview.
- [`connection`](avcapturevideopreviewlayer/connection.md) — An object that describes the connection from the layer to a particular input port.
- [`setSessionWithNoConnection(_:)`](avcapturevideopreviewlayer/setsessionwithnoconnection(__)~a8b460.md) — Associates a session with the layer without automatically forming a connection to an eligible input port.

### Converting between coordinate spaces

- [`layerPointConverted(fromCaptureDevicePoint:)`](avcapturevideopreviewlayer/layerpointconverted(fromcapturedevicepoint_)~6b28c0.md) — Converts a point from the coordinate space of the capture device to the coordinate space of the layer.
- [`captureDevicePointConverted(fromLayerPoint:)`](avcapturevideopreviewlayer/capturedevicepointconverted(fromlayerpoint_)~530468.md) — Converts a point from layer coordinates to the coordinate space of the capture device.
- [`layerRectConverted(fromMetadataOutputRect:)`](avcapturevideopreviewlayer/layerrectconverted(frommetadataoutputrect_)~140de0.md) — Converts a rectangle from metadata output coordinates to the coordinate space of the layer.
- [`metadataOutputRectConverted(fromLayerRect:)`](avcapturevideopreviewlayer/metadataoutputrectconverted(fromlayerrect_)~fbaf4f.md) — Converts a rectangle from layer coordinates to the coordinate space of the metadata output.
- [`transformedMetadataObject(for:)`](avcapturevideopreviewlayer/transformedmetadataobject(for_)~d835c9.md) — Converts a metadata object’s visual properties to layer coordinates.

### Deprecated

- [Deprecated symbols](avcapturevideopreviewlayer-deprecated-symbols.md) — Review unsupported symbols and their replacements.

## Relationships

### Inherits From

- [`CALayer`](../quartzcore/calayer.md) — An object that manages image-based content and allows you to perform animations on that content.

### Conforms To

- [`CAMediaTiming`](../quartzcore/camediatiming.md) — Methods that model a hierarchical timing system, allowing objects to map time between their parent and local time.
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

### Capture preview

- [`AVCaptureAudioPreviewOutput`](avcaptureaudiopreviewoutput.md) — A capture output that provides a preview of the captured audio.
