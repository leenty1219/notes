---
title: "quantityType"
path: /documentation/healthkit/hkquantityseriessamplebuilder/quantitytype
url: https://developer.apple.com/documentation/healthkit/hkquantityseriessamplebuilder/quantitytype
kind: property
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 5.0+"
---

# quantityType

*Instance Property*

The quantity type for the series.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 5.0+

```swift
@NSCopying var quantityType: HKQuantityType { get }
```

## See Also

### Creating a Quantity Series Builder

- [`init(healthStore:quantityType:startDate:device:)`](init(healthstore_quantitytype_startdate_device_)~463cdb.md) — Creates a new quantity series builder.
- [`startDate`](startdate.md) — The starting date and time for the sample.
- [`device`](device.md) — The device providing the data.
