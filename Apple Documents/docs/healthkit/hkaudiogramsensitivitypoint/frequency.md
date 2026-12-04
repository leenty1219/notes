---
title: "frequency"
path: /documentation/healthkit/hkaudiogramsensitivitypoint/frequency
url: https://developer.apple.com/documentation/healthkit/hkaudiogramsensitivitypoint/frequency
kind: property
module: HealthKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# frequency

*Instance Property*

The frequency tested in the hearing test.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@NSCopying var frequency: HKQuantity { get }
```

## Discussion

This object uses [`hertz()`](../hkunit/hertz().md) units.

## See Also

### Accessing Data

- [`leftEarSensitivity`](leftearsensitivity.md) — The sensitivity of the left ear. *(deprecated)*
- [`rightEarSensitivity`](rightearsensitivity.md) — The sensitivity of the right ear. *(deprecated)*
