---
title: "manager(_:didUpdate:)"
path: /documentation/coremotion/cmwatersubmersionmanagerdelegate/manager(_:didupdate:)-18wua
url: https://developer.apple.com/documentation/coremotion/cmwatersubmersionmanagerdelegate/manager(_:didupdate:)-18wua
kind: method
module: Core Motion
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# manager(_:didUpdate:)

*Instance Method*

Provides the delegate with updated water temperature data.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
optional func manager(_ manager: CMWaterSubmersionManager, didUpdate measurement: CMWaterTemperature)
```

## Parameters

- `manager`: The manager for water submersion data.
- `measurement`: A data object that contains information about the water temperature and the measurement’s uncertainty.

## Discussion

Implement this method to receive water temperature updates. The system sends temperature updates three times a second while submerged. When on the surface, the system provides updates at a slower rate, and may stop providing updates if the device isn’t moving.

```swift
nonisolated func manager(_ manager: CMWaterSubmersionManager, didUpdate measurement: CMWaterTemperature) {
    let temp = measurement.temperature
    let uncertainty = measurement.temperatureUncertainty
    let currentTemperature = "\(temp.value) +/- \(uncertainty.value) \(temp.unit)"

    logger.info(("*** \(currentTemperature) ***"))

    Task {
        await myAdd(temperature:measurement)
    }
}
```

## See Also

### Receiving updates

- [`manager(_:didUpdate:)`](manager(__didupdate_)-6qux6~55c59f.md) — Tells the delegate when a water submersion event occurs.
- [`manager(_:didUpdate:)`](manager(__didupdate_)-7nhjb~b5e963.md) — Provides the delegate with a new set of pressure and depth measurements.
- [`manager(_:errorOccurred:)`](manager(__erroroccurred_)~0ab098.md) — Tells the delegate when an error occurs.
