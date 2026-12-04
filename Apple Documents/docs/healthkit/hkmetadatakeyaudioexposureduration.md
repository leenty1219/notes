---
title: "HKMetadataKeyAudioExposureDuration"
path: /documentation/healthkit/hkmetadatakeyaudioexposureduration
url: https://developer.apple.com/documentation/healthkit/hkmetadatakeyaudioexposureduration
kind: var
module: HealthKit
platforms: "iOS 14.2+, iPadOS 14.2+, Mac Catalyst 14.2+, macOS 13.0+, visionOS 1.0+, watchOS 7.1+"
---

# HKMetadataKeyAudioExposureDuration

*Global Variable*

The audio exposure event’s duration.

**Availability:** iOS 14.2+, iPadOS 14.2+, Mac Catalyst 14.2+, macOS 13.0+, visionOS 1.0+, watchOS 7.1+

```swift
let HKMetadataKeyAudioExposureDuration: String
```

## Discussion

Use this key on headphone audio exposure events. It takes an [`HKQuantity`](hkquantity.md) containing the audio level measured in units of time.

## See Also

### Metadata Keys

- [`HKMetadataKeyAudioExposureLevel`](hkmetadatakeyaudioexposurelevel.md) — The audio level associated with an audio event.
