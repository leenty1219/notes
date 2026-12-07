---
title: "AVCaptureMetadataOutput"
path: /documentation/avfoundation/avcapturemetadataoutput
url: https://developer.apple.com/documentation/avfoundation/avcapturemetadataoutput
kind: class
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 14.0+, macOS 13.0+, tvOS 17.0+"
---

# AVCaptureMetadataOutput

*Class*

A capture output for processing timed metadata produced by a capture session.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 14.0+, macOS 13.0+, tvOS 17.0+

```swift
class AVCaptureMetadataOutput
```

## Overview

An `AVCaptureMetadataOutput` object intercepts metadata objects emitted by its associated capture connection and forwards them to a delegate object for processing. You can use instances of this class to process specific types of metadata included with the input data. You use this class the way you do other output objects, typically by adding it as an output to an [`AVCaptureSession`](avcapturesession.md) object.

## Topics

### Creating metadata output

- [`init()`](avcapturemetadataoutput/init().md) — Creates a new capture metadata output.

### Configuring metadata capture

- [`availableMetadataObjectTypes`](avcapturemetadataoutput/availablemetadataobjecttypes.md) — An array of strings identifying the types of metadata objects that can be captured.
- [`metadataObjectTypes`](avcapturemetadataoutput/metadataobjecttypes.md) — An array of strings identifying the types of metadata objects  to process.
- [`rectOfInterest`](avcapturemetadataoutput/rectofinterest.md) — A rectangle of interest for limiting the search area for visual metadata.
- [`requiredMetadataObjectTypesForCinematicVideoCapture`](avcapturemetadataoutput/requiredmetadataobjecttypesforcinematicvideocapture.md) — The required metadata object types when Cinematic Video capture is enabled.

### Receiving captured metadata objects

- [`setMetadataObjectsDelegate(_:queue:)`](avcapturemetadataoutput/setmetadataobjectsdelegate(__queue_)~deb972.md) — Sets the delegate and dispatch queue to use handle callbacks.
- [`metadataObjectsDelegate`](avcapturemetadataoutput/metadataobjectsdelegate.md) — The delegate of the capture metadata output object.
- [`metadataObjectsCallbackQueue`](avcapturemetadataoutput/metadataobjectscallbackqueue.md) — The dispatch queue on which to execute the delegate’s methods.
- [`AVCaptureMetadataOutputObjectsDelegate`](avcapturemetadataoutputobjectsdelegate.md) — Methods for receiving metadata produced by a metadata capture output.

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

### Metadata capture

- [`AVCaptureMetadataInput`](avcapturemetadatainput.md) — A capture input for providing timed metadata to a capture session.
- [`AVMetadataObject`](avmetadataobject.md) — The abstract superclass for objects provided by a metadata capture output.
- [Metadata types](metadata-types.md) — Inspect the supported metadata object types that the framework supports.
