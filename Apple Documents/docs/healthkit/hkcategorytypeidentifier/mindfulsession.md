---
title: "mindfulSession"
path: /documentation/healthkit/hkcategorytypeidentifier/mindfulsession
url: https://developer.apple.com/documentation/healthkit/hkcategorytypeidentifier/mindfulsession
kind: property
module: HealthKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 3.0+"
---

# mindfulSession

*Type Property*

A category sample type for recording a mindful session.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 3.0+

```swift
static let mindfulSession: HKCategoryTypeIdentifier
```

## Discussion

Use a [`HKCategoryValue.notApplicable`](../hkcategoryvalue/notapplicable.md) value with these samples.

## See Also

### Related Documentation

- [`HKCategoryValue`](../hkcategoryvalue.md) — Categories that are undefined.
- [`HKCategoryTypeIdentifier`](../hkcategorytypeidentifier.md) — Identifiers for creating category types.
- [`HKCategoryType`](../hkcategorytype.md) — A type that identifies samples that contain a value from a small set of possible values.
- [`HKCategorySample`](../hkcategorysample.md) — A sample with values from a short list of possible values.

### Mindfulness and sleep

- [`sleepAnalysis`](sleepanalysis.md) — A category sample type for sleep analysis information.
- [`appleSleepingWristTemperature`](../hkquantitytypeidentifier/applesleepingwristtemperature.md) — A quantity sample type that records the wrist temperature during sleep.
- [`HKAppleSleepingBreathingDisturbancesClassification`](../hkapplesleepingbreathingdisturbancesclassification.md)
