---
title: "sensitivity"
path: /documentation/healthkit/hkaudiogramsensitivitytest/sensitivity
url: https://developer.apple.com/documentation/healthkit/hkaudiogramsensitivitytest/sensitivity
kind: property
module: HealthKit
platforms: "iOS 18.1+, iPadOS 18.1+, Mac Catalyst 18.1+, macOS 15.1+, visionOS 2.1+, watchOS 11.1+"
---

# sensitivity

*Instance Property*

**Availability:** iOS 18.1+, iPadOS 18.1+, Mac Catalyst 18.1+, macOS 15.1+, visionOS 2.1+, watchOS 11.1+

```swift
@NSCopying var sensitivity: HKQuantity { get }
```

## Discussion

Ear sensitivity measured in dB from a baseline of 0 dB. Reduced hearing sensitivity corresponds to an increase from 0 dB. The unit of measurement is `HKUnit.decibelHearingLevelUnit` or “dBHL”.
