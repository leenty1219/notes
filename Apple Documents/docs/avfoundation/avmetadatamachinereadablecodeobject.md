---
title: "AVMetadataMachineReadableCodeObject"
path: /documentation/avfoundation/avmetadatamachinereadablecodeobject
url: https://developer.apple.com/documentation/avfoundation/avmetadatamachinereadablecodeobject
kind: class
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 9.0+"
---

# AVMetadataMachineReadableCodeObject

*Class*

Barcode information detected by a metadata capture output.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 9.0+

```swift
class AVMetadataMachineReadableCodeObject
```

## Overview

The `AVMetadataMachineReadableCodeObject` class is a concrete subclass of [`AVMetadataObject`](avmetadataobject.md) defining the features of a detected one-dimensional or two-dimensional barcode.

An `AVMetadataMachineReadableCodeObject` instance represents a single detected machine readable code in an image.  It’s an immutable object describing the features and payload of a barcode.

On supported platforms, the [`AVCaptureMetadataOutput`](avcapturemetadataoutput.md) class outputs arrays of detected machine readable code objects.

## Topics

### Getting machine-readable code values

- [`corners`](avmetadatamachinereadablecodeobject/corners-58qbe.md) — A Swift array of corner points.
- [`descriptor`](avmetadatamachinereadablecodeobject/descriptor.md) — A barcode description for use in Core Image.
- [`stringValue`](avmetadatamachinereadablecodeobject/stringvalue.md) — Returns the error-corrected data decoded into a human-readable string.

### Constants

- [Machine-readable object types](machine-readable-object-types.md) — Constants used to specify the type of barcode to scan.

## Relationships

### Inherits From

- [`AVMetadataObject`](avmetadataobject.md) — The abstract superclass for objects provided by a metadata capture output.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
