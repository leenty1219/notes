---
title: "AVCaptureMetadataInput"
path: /documentation/avfoundation/avcapturemetadatainput
url: https://developer.apple.com/documentation/avfoundation/avcapturemetadatainput
kind: class
module: AVFoundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# AVCaptureMetadataInput

*Class*

A capture input for providing timed metadata to a capture session.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
class AVCaptureMetadataInput
```

## Overview

This class provides input to an [`AVCaptureSession`](avcapturesession.md). An instance of [`AVCaptureMetadataInput`](avcapturemetadatainput.md) can present one and only one [`AVCaptureInput.Port`](avcaptureinput/port.md) connected to an [`AVCaptureMovieFileOutput`](avcapturemoviefileoutput.md). Provide metadata through the input port by conforming to a [`CMFormatDescription`](../coremedia/cmformatdescription.md) and supplying [`AVMetadataItem`](avmetadataitem.md) objects in an [`AVTimedMetadataGroup`](avtimedmetadatagroup.md).

## Topics

### Creating metadata input

- [`init(formatDescription:clock:)`](avcapturemetadatainput/init(formatdescription_clock_)~73a2fd.md) — Creates capture metadata input to provide timed groups to a capture session.

### Providing metadata

- [`append(_:)`](avcapturemetadatainput/append(__)~1fd0af.md) — Provides metadata to the capture session.

## Relationships

### Inherits From

- [`AVCaptureInput`](avcaptureinput.md) — An abstract superclass for objects that provide input data to a capture session.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Metadata capture

- [`AVCaptureMetadataOutput`](avcapturemetadataoutput.md) — A capture output for processing timed metadata produced by a capture session.
- [`AVMetadataObject`](avmetadataobject.md) — The abstract superclass for objects provided by a metadata capture output.
- [Metadata types](metadata-types.md) — Inspect the supported metadata object types that the framework supports.
