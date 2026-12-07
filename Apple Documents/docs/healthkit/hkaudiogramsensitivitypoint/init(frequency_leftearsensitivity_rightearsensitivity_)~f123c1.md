---
title: "init(frequency:leftEarSensitivity:rightEarSensitivity:)"
path: /documentation/healthkit/hkaudiogramsensitivitypoint/init(frequency:leftearsensitivity:rightearsensitivity:)
url: https://developer.apple.com/documentation/healthkit/hkaudiogramsensitivitypoint/init(frequency:leftearsensitivity:rightearsensitivity:)
kind: init
module: HealthKit
platforms: "iOS 13.0+ (deprecated 18.1), iPadOS 13.0+ (deprecated 18.1), Mac Catalyst 13.1+ (deprecated 18.1), macOS 13.0+, visionOS 1.0+ (deprecated 2.1), watchOS 6.0+ (deprecated 11.1)"
---

# init(frequency:leftEarSensitivity:rightEarSensitivity:)

*Initializer*

Creates a new sensitivity point.

**Availability:** iOS 13.0+ (deprecated 18.1), iPadOS 13.0+ (deprecated 18.1), Mac Catalyst 13.1+ (deprecated 18.1), macOS 13.0+, visionOS 1.0+ (deprecated 2.1), watchOS 6.0+ (deprecated 11.1)

```swift
convenience init(frequency: HKQuantity, leftEarSensitivity: HKQuantity?, rightEarSensitivity: HKQuantity?) throws
```

## Parameters

- `frequency`: The frequency tested. This object uses [`hertz()`](../hkunit/hertz().md) units.
- `leftEarSensitivity`: The sensitivity of the left ear, measured in attenuated dB from a baseline of 0 db. This object uses [`decibelHearingLevel()`](../hkunit/decibelhearinglevel().md) units.
- `rightEarSensitivity`: The sensitivity of the right ear, measured in attenuated dB from a baseline of 0 db. This object uses [`decibelHearingLevel()`](../hkunit/decibelhearinglevel().md) units.
