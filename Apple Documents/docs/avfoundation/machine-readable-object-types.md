---
title: "Machine-readable object types"
path: /documentation/avfoundation/machine-readable-object-types
url: https://developer.apple.com/documentation/avfoundation/machine-readable-object-types
kind: collectionGroup
module: AVFoundation
---

# Machine-readable object types

*API Collection*

Constants used to specify the type of barcode to scan.

## Overview

These constants are used in conjunction with the [`AVCaptureMetadataOutput`](avcapturemetadataoutput.md) class’s [`metadataObjectTypes`](avcapturemetadataoutput/metadataobjecttypes.md) property to specify the type (“symbology”) of barcode to scan. When a barcode is detected, the type property of `AVMetadataMachineReadableCodeObject` reflects the constant for the detected barcode’s symbology.

## Topics

### Constants

- [`upce`](avmetadataobject/objecttype/upce.md) — A constant that identifies the UPC-E symbology.
- [`code39`](avmetadataobject/objecttype/code39.md) — A constant that identifies the Code 39 symbology.
- [`code39Mod43`](avmetadataobject/objecttype/code39mod43.md) — A constant that identifies the Code 39 mod 43 symbology.
- [`ean13`](avmetadataobject/objecttype/ean13.md) — A constant that identifies the EAN-13 symbology.
- [`ean8`](avmetadataobject/objecttype/ean8.md) — A constant that identifies the EAN-8 symbology.
- [`code93`](avmetadataobject/objecttype/code93.md) — A constant that identifies the Code 93 symbology.
- [`code128`](avmetadataobject/objecttype/code128.md) — A constant that identifies the Code 128 symbology.
- [`pdf417`](avmetadataobject/objecttype/pdf417.md) — A constant that identifies the PDF417 symbology.
- [`qr`](avmetadataobject/objecttype/qr.md) — A constant that identifies the QR symbology.
- [`aztec`](avmetadataobject/objecttype/aztec.md) — A constant that identifies the Aztec symbology.
- [`interleaved2of5`](avmetadataobject/objecttype/interleaved2of5.md) — A constant that identifies the Interleaved 2 of 5 symbology.
- [`itf14`](avmetadataobject/objecttype/itf14.md) — A constant that identifies the ITF14 symbology.
- [`dataMatrix`](avmetadataobject/objecttype/datamatrix.md) — A constant that identifies the DataMatrix symbology.
