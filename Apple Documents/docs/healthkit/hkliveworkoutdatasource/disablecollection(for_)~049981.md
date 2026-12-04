---
title: "disableCollection(for:)"
path: /documentation/healthkit/hkliveworkoutdatasource/disablecollection(for:)
url: https://developer.apple.com/documentation/healthkit/hkliveworkoutdatasource/disablecollection(for:)
kind: method
module: HealthKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS, watchOS 5.0+"
---

# disableCollection(for:)

*Instance Method*

Stops automatically calculating statistics for the quantity type.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS, watchOS 5.0+

```swift
func disableCollection(for quantityType: HKQuantityType)
```

## Mentioned in

- [Dividing a HealthKit workout into activities](../dividing-a-healthkit-workout-into-activities.md)

## See Also

### Calculating statistics

- [`enableCollection(for:predicate:)`](enablecollection(for_predicate_)~e82302.md) — Begins automatically calculating statistics for samples that match the quantity type and predicate.
