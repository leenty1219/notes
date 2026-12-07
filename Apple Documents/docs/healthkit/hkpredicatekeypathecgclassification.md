---
title: "HKPredicateKeyPathECGClassification"
path: /documentation/healthkit/hkpredicatekeypathecgclassification
url: https://developer.apple.com/documentation/healthkit/hkpredicatekeypathecgclassification
kind: var
module: HealthKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+"
---

# HKPredicateKeyPathECGClassification

*Global Variable*

The key path for the sample’s classification.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+

```swift
let HKPredicateKeyPathECGClassification: String
```

## Discussion

Use this constant whenever you want to include the ECG’s classification in a predicate format string. Add a `%K` placeholder to the format string, and then pass this constant as an argument.

## See Also

### Related Documentation

- [`HKElectrocardiogram.Classification`](hkelectrocardiogram/classification-swift.enum.md) — Classifications returned by Apple Watch’s ECG algorithm.

### Specifying Predicate Key Paths

- [`HKPredicateKeyPathECGSymptomsStatus`](hkpredicatekeypathecgsymptomsstatus.md) — The key path for the sample’s symptom status.
- [`HKPredicateKeyPathAverageHeartRate`](hkpredicatekeypathaverageheartrate.md) — The key path for the sample’s average heart rate.
