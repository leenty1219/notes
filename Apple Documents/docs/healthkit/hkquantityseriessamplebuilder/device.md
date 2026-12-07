---
title: "device"
path: /documentation/healthkit/hkquantityseriessamplebuilder/device
url: https://developer.apple.com/documentation/healthkit/hkquantityseriessamplebuilder/device
kind: property
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 5.0+"
---

# device

*Instance Property*

The device providing the data.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 5.0+

```swift
@NSCopying var device: HKDevice? { get }
```

## See Also

### Creating a Quantity Series Builder

- [`init(healthStore:quantityType:startDate:device:)`](init(healthstore_quantitytype_startdate_device_)~463cdb.md) — Creates a new quantity series builder.
- [`quantityType`](quantitytype.md) — The quantity type for the series.
- [`startDate`](startdate.md) — The starting date and time for the sample.
