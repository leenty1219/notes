---
title: "startDate"
path: /documentation/healthkit/hkquantityseriessamplebuilder/startdate
url: https://developer.apple.com/documentation/healthkit/hkquantityseriessamplebuilder/startdate
kind: property
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 5.0+"
---

# startDate

*Instance Property*

The starting date and time for the sample.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 5.0+

```swift
var startDate: Date { get }
```

## See Also

### Creating a Quantity Series Builder

- [`init(healthStore:quantityType:startDate:device:)`](init(healthstore_quantitytype_startdate_device_)~463cdb.md) — Creates a new quantity series builder.
- [`quantityType`](quantitytype.md) — The quantity type for the series.
- [`device`](device.md) — The device providing the data.
