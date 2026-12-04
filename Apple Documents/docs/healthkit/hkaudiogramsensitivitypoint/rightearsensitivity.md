---
title: "rightEarSensitivity"
path: /documentation/healthkit/hkaudiogramsensitivitypoint/rightearsensitivity
url: https://developer.apple.com/documentation/healthkit/hkaudiogramsensitivitypoint/rightearsensitivity
kind: property
module: HealthKit
platforms: "iOS 13.0+ (deprecated 18.1), iPadOS 13.0+ (deprecated 18.1), Mac Catalyst 13.1+ (deprecated 18.1), macOS 13.0+, visionOS 1.0+ (deprecated 2.1), watchOS 6.0+ (deprecated 11.1)"
---

# rightEarSensitivity

*Instance Property*

The sensitivity of the right ear.

**Availability:** iOS 13.0+ (deprecated 18.1), iPadOS 13.0+ (deprecated 18.1), Mac Catalyst 13.1+ (deprecated 18.1), macOS 13.0+, visionOS 1.0+ (deprecated 2.1), watchOS 6.0+ (deprecated 11.1)

```swift
@NSCopying var rightEarSensitivity: HKQuantity? { get }
```

## Discussion

This object uses [`decibelHearingLevel()`](../hkunit/decibelhearinglevel().md) units to measure sensitivity in attenuated dB from a baseline of 0 dB.

## See Also

### Accessing Data

- [`frequency`](frequency.md) — The frequency tested in the hearing test.
- [`leftEarSensitivity`](leftearsensitivity.md) — The sensitivity of the left ear. *(deprecated)*
