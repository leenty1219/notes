---
title: "enableCollection(for:predicate:)"
path: /documentation/healthkit/hkliveworkoutdatasource/enablecollection(for:predicate:)
url: https://developer.apple.com/documentation/healthkit/hkliveworkoutdatasource/enablecollection(for:predicate:)
kind: method
module: HealthKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS, watchOS 5.0+"
---

# enableCollection(for:predicate:)

*Instance Method*

Begins automatically calculating statistics for samples that match the quantity type and predicate.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS, watchOS 5.0+

```swift
func enableCollection(for quantityType: HKQuantityType, predicate: NSPredicate?)
```

## Mentioned in

- [Dividing a HealthKit workout into activities](../dividing-a-healthkit-workout-into-activities.md)

## See Also

### Calculating statistics

- [`disableCollection(for:)`](disablecollection(for_)~049981.md) — Stops automatically calculating statistics for the quantity type.
