---
title: "init(healthStore:quantityType:startDate:device:)"
path: /documentation/healthkit/hkquantityseriessamplebuilder/init(healthstore:quantitytype:startdate:device:)
url: https://developer.apple.com/documentation/healthkit/hkquantityseriessamplebuilder/init(healthstore:quantitytype:startdate:device:)
kind: init
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 5.0+"
---

# init(healthStore:quantityType:startDate:device:)

*Initializer*

Creates a new quantity series builder.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 5.0+

```swift
init(healthStore: HKHealthStore, quantityType: HKQuantityType, startDate: Date, device: HKDevice?)
```

## Parameters

- `healthStore`: The HealthKit store.
- `quantityType`: The sample’s quantity type.
- `startDate`: The sample’s start date.
- `device`: An object representing the device that provided the data. Pass `nil` if the app is generating its own data.

## See Also

### Creating a Quantity Series Builder

- [`quantityType`](quantitytype.md) — The quantity type for the series.
- [`startDate`](startdate.md) — The starting date and time for the sample.
- [`device`](device.md) — The device providing the data.
