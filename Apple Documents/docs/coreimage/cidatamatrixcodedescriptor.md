---
title: "CIDataMatrixCodeDescriptor"
path: /documentation/coreimage/cidatamatrixcodedescriptor
url: https://developer.apple.com/documentation/coreimage/cidatamatrixcodedescriptor
kind: class
module: Core Image
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# CIDataMatrixCodeDescriptor

*Class*

A concrete subclass the Core Image Barcode Descriptor that represents an Data Matrix code symbol.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
class CIDataMatrixCodeDescriptor
```

## Overview

A Data Matrix code symbol is a 2D barcode format defined by the ISO/IEC 16022:2006(E) standard. It encodes data in square or rectangular symbol with solid lines on the left and bottom sides

## Topics

### Creating a Descriptor

- [`init(payload:rowCount:columnCount:eccVersion:)`](cidatamatrixcodedescriptor/init(payload_rowcount_columncount_eccversion_)~915296.md) — Initializes a Data Matrix code descriptor for the given payload and parameters.

### Examining a Descriptor

- [`errorCorrectedPayload`](cidatamatrixcodedescriptor/errorcorrectedpayload-swift.property.md) — The error-corrected payload containing the data encoded in the Data Matrix code symbol.
- [`rowCount`](cidatamatrixcodedescriptor/rowcount-swift.property.md) — The number of rows in the Data Matrix code symbol.
- [`columnCount`](cidatamatrixcodedescriptor/columncount-swift.property.md) — The number of columns in the Data Matrix code symbol.
- [`eccVersion`](cidatamatrixcodedescriptor/eccversion-swift.property.md) — The error correction version of the Data Matrix code symbol.

### Error Correction Constants

- [`CIDataMatrixCodeDescriptor.ECCVersion`](cidatamatrixcodedescriptor/eccversion-swift.enum.md) — Constants indicating the Data Matrix code ECC version.

## Relationships

### Inherits From

- [`CIBarcodeDescriptor`](cibarcodedescriptor.md) — An abstract base class that represents a machine-readable code’s attributes.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Barcode Descriptions

- [`CIBarcodeDescriptor`](cibarcodedescriptor.md) — An abstract base class that represents a machine-readable code’s attributes.
- [`CIQRCodeDescriptor`](ciqrcodedescriptor.md) — A concrete subclass of the Core Image Barcode Descriptor that represents a square QR code symbol.
- [`CIAztecCodeDescriptor`](ciazteccodedescriptor.md) — A concrete subclass the Core Image Barcode Descriptor that represents an Aztec code symbol.
- [`CIPDF417CodeDescriptor`](cipdf417codedescriptor.md) — A concrete subclass of Core Image Barcode Descriptor that represents a PDF417 symbol.
