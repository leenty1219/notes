---
title: "Feature Detection Keys"
path: /documentation/coreimage/feature-detection-keys
url: https://developer.apple.com/documentation/coreimage/feature-detection-keys
kind: collectionGroup
module: Core Image
---

# Feature Detection Keys

*API Collection*

Keys used in the options dictionary for [`features(in:options:)`](cidetector/features(in_options_)~d6d6ee.md).

## Topics

### Constants

- [`CIDetectorImageOrientation`](cidetectorimageorientation.md) — An option for the display orientation of the image whose features you want to detect.
- [`CIDetectorEyeBlink`](cidetectoreyeblink.md) — An option for whether Core Image will perform additional processing to recognize closed eyes in detected faces.
- [`CIDetectorSmile`](cidetectorsmile.md) — An option for whether Core Image will perform additional processing to recognize smiles in detected faces.
- [`CIDetectorFocalLength`](cidetectorfocallength.md) — An option identifying the focal length in pixels used in capturing images to be processed by the detector.
- [`CIDetectorAspectRatio`](cidetectoraspectratio.md) — An option specifying the aspect ratio (width divided by height) of rectangles to search for.
- [`CIDetectorReturnSubFeatures`](cidetectorreturnsubfeatures.md) — An option specifying whether to return feature information for components of detected features.

## See Also

### Constants

- [Detector Types](detector-types.md) — Strings used to declare the detector for which you are interested.
- [Detector Configuration Keys](detector-configuration-keys.md) — Keys used in the options dictionary to configure a detector.
- [Detector Accuracy Options](detector-accuracy-options.md) — Value options used to specify the desired accuracy of the detector.
