---
title: "Detector Types"
path: /documentation/coreimage/detector-types
url: https://developer.apple.com/documentation/coreimage/detector-types
kind: collectionGroup
module: Core Image
---

# Detector Types

*API Collection*

Strings used to declare the detector for which you are interested.

## Topics

### Constants

- [`CIDetectorTypeFace`](cidetectortypeface.md) — A detector that searches for faces in a still image or video, returning [`CIFaceFeature`](cifacefeature.md) objects that provide information about detected faces.
- [`CIDetectorTypeRectangle`](cidetectortyperectangle.md) — A detector that searches for rectangular areas in a still image or video, returning [`CIRectangleFeature`](cirectanglefeature.md) objects that provide information about detected regions.
- [`CIDetectorTypeQRCode`](cidetectortypeqrcode.md) — A detector that searches for Quick Response codes (a type of 2D barcode) in a still image or video, returning [`CIQRCodeFeature`](ciqrcodefeature.md) objects that provide information about detected barcodes.
- [`CIDetectorTypeText`](cidetectortypetext.md) — A detector that searches for text in a still image or video, returning [`CITextFeature`](citextfeature.md) objects that provide information about detected regions.

## See Also

### Constants

- [Detector Configuration Keys](detector-configuration-keys.md) — Keys used in the options dictionary to configure a detector.
- [Detector Accuracy Options](detector-accuracy-options.md) — Value options used to specify the desired accuracy of the detector.
- [Feature Detection Keys](feature-detection-keys.md) — Keys used in the options dictionary for [`features(in:options:)`](cidetector/features(in_options_)~d6d6ee.md).
