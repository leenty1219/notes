---
title: "audioExposureEvent"
path: /documentation/healthkit/hkcategorytypeidentifier/audioexposureevent
url: https://developer.apple.com/documentation/healthkit/hkcategorytypeidentifier/audioexposureevent
kind: property
module: HealthKit
platforms: "iOS 13.0+ (deprecated 14.0), iPadOS 13.0+ (deprecated 14.0), Mac Catalyst 13.1+ (deprecated 14.0), macOS, visionOS 1.0+ (deprecated 1.0), watchOS 6.0+ (deprecated 7.0)"
---

# audioExposureEvent

*Type Property*

A category sample type for audio exposure events.

**Availability:** iOS 13.0+ (deprecated 14.0), iPadOS 13.0+ (deprecated 14.0), Mac Catalyst 13.1+ (deprecated 14.0), macOS, visionOS 1.0+ (deprecated 1.0), watchOS 6.0+ (deprecated 7.0)

```swift
static let audioExposureEvent: HKCategoryTypeIdentifier
```

## Discussion

These samples use values from [`HKCategoryValueAudioExposureEvent`](../hkcategoryvalueaudioexposureevent.md).

## Topics

### Metadata Keys

- [`HKMetadataKeyAudioExposureLevel`](../hkmetadatakeyaudioexposurelevel.md) — The audio level associated with an audio event.

## See Also

### Hearing

- [`environmentalAudioExposure`](../hkquantitytypeidentifier/environmentalaudioexposure.md) — A quantity sample type that measures audio exposure to sounds in the environment.
- [`headphoneAudioExposure`](../hkquantitytypeidentifier/headphoneaudioexposure.md) — A quantity sample type that measures audio exposure from headphones.
- [`environmentalAudioExposureEvent`](environmentalaudioexposureevent.md) — A category sample type that records exposure to potentially damaging sounds from the environment.
- [`headphoneAudioExposureEvent`](headphoneaudioexposureevent.md) — A category sample type that records exposure to potentially damaging sounds from headphones.
