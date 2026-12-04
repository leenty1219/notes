---
title: "HKMetadataKeyAudioExposureLevel"
path: /documentation/healthkit/hkmetadatakeyaudioexposurelevel
url: https://developer.apple.com/documentation/healthkit/hkmetadatakeyaudioexposurelevel
kind: var
module: HealthKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# HKMetadataKeyAudioExposureLevel

*Global Variable*

The audio level associated with an audio event.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
let HKMetadataKeyAudioExposureLevel: String
```

## Discussion

Use this key on audio exposure events. It takes an [`HKQuantity`](hkquantity.md) containing the audio level measured in [`decibelAWeightedSoundPressureLevel()`](hkunit/decibelaweightedsoundpressurelevel().md) units.
