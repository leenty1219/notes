---
title: "Detector Configuration Keys"
path: /documentation/coreimage/detector-configuration-keys
url: https://developer.apple.com/documentation/coreimage/detector-configuration-keys
kind: collectionGroup
module: Core Image
---

# Detector Configuration Keys

*API Collection*

Keys used in the options dictionary to configure a detector.

## Topics

### Constants

- [`CIDetectorAccuracy`](cidetectoraccuracy.md) — A key used to specify the desired accuracy for the detector.
- [`CIDetectorTracking`](cidetectortracking.md) — A key used to enable or disable face tracking for the detector. Use this option when you want to track faces across frames in a video.
- [`CIDetectorMinFeatureSize`](cidetectorminfeaturesize.md) — A key used to specify the minimum size that the detector will recognize as a feature.
- [`CIDetectorNumberOfAngles`](cidetectornumberofangles.md) — The number of perspectives to use for detecting a face in video input.
- [`CIDetectorMaxFeatureCount`](cidetectormaxfeaturecount.md) — The key to the configuration dictionary whose value represents the maximum number of features the detector should return.

## See Also

### Constants

- [Detector Types](detector-types.md) — Strings used to declare the detector for which you are interested.
- [Detector Accuracy Options](detector-accuracy-options.md) — Value options used to specify the desired accuracy of the detector.
- [Feature Detection Keys](feature-detection-keys.md) — Keys used in the options dictionary for [`features(in:options:)`](cidetector/features(in_options_)~d6d6ee.md).
