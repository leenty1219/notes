---
title: "HKMetadataKeyVO2MaxValue"
path: /documentation/healthkit/hkmetadatakeyvo2maxvalue
url: https://developer.apple.com/documentation/healthkit/hkmetadatakeyvo2maxvalue
kind: var
module: HealthKit
platforms: "iOS 14.3+, iPadOS 14.3+, Mac Catalyst 14.3+, macOS 13.0+, visionOS 1.0+, watchOS 7.2+"
---

# HKMetadataKeyVO2MaxValue

*Global Variable*

The maximum oxygen consumption rate during exercise of increasing intensity.

**Availability:** iOS 14.3+, iPadOS 14.3+, Mac Catalyst 14.3+, macOS 13.0+, visionOS 1.0+, watchOS 7.2+

```swift
let HKMetadataKeyVO2MaxValue: String
```

## Discussion

The system sets this key on [`lowCardioFitnessEvent`](hkcategorytypeidentifier/lowcardiofitnessevent.md) samples. It contains the value of the VO2 max measurement that triggered the event. The value of this key is an [`HKQuantity`](hkquantity.md) object with a unit of `ml/kg/min`. For more information on working with complex units, see [`unitMultiplied(by:)`](hkunit/unitmultiplied(by_)~a17024.md), [`unitDivided(by:)`](hkunit/unitdivided(by_)~bc50ed.md), and [`init(from:)`](hkunit/init(from_)-9qont~8920cc.md).

## See Also

### Cardio Fitness Keys

- [`HKMetadataKeyLowCardioFitnessEventThreshold`](hkmetadatakeylowcardiofitnesseventthreshold.md) — The VO2 max threshold used to categorize low-level cardio fitness events.
