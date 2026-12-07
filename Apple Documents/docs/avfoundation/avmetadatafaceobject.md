---
title: "AVMetadataFaceObject"
path: /documentation/avfoundation/avmetadatafaceobject
url: https://developer.apple.com/documentation/avfoundation/avmetadatafaceobject
kind: class
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 14.0+, macOS 10.10+, tvOS 9.0+"
---

# AVMetadataFaceObject

*Class*

Face information detected by a metadata capture output.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 14.0+, macOS 10.10+, tvOS 9.0+

```swift
class AVMetadataFaceObject
```

## Mentioned in

- [Configuring camera capture to collect a Portrait Effects matte](configuring-camera-capture-to-collect-a-portrait-effects-matte.md)

## Overview

The `AVMetadataFaceObject` class is a concrete subclass of [`AVMetadataObject`](avmetadataobject.md) that defines the features of a single detected face. You can retrieve instances of this class from the output of an [`AVCaptureMetadataOutput`](avcapturemetadataoutput.md) object on devices that support face detection.

## Topics

### Getting the face identifier

- [`faceID`](avmetadatafaceobject/faceid.md) — The unique ID for this face metadata object.

### Accessing the face detection data

- [`hasRollAngle`](avmetadatafaceobject/hasrollangle.md) — A Boolean value indicating whether there is a valid roll angle associated with the face.
- [`rollAngle`](avmetadatafaceobject/rollangle.md) — The roll angle of the face specified in degrees.
- [`hasYawAngle`](avmetadatafaceobject/hasyawangle.md) — A Boolean value indicating whether there is a valid yaw angle associated with the face.
- [`yawAngle`](avmetadatafaceobject/yawangle.md) — The yaw angle of the face specified in degrees.

### Constants

- [Face metadata type](face-metadata-type.md) — A metadata type string for face detection metadata.

## Relationships

### Inherits From

- [`AVMetadataObject`](avmetadataobject.md) — The abstract superclass for objects provided by a metadata capture output.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
