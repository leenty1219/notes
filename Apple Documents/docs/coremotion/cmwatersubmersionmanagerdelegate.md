---
title: "CMWaterSubmersionManagerDelegate"
path: /documentation/coremotion/cmwatersubmersionmanagerdelegate
url: https://developer.apple.com/documentation/coremotion/cmwatersubmersionmanagerdelegate
kind: protocol
module: Core Motion
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# CMWaterSubmersionManagerDelegate

*Protocol*

A delegate that receives updates about ambient pressure, water pressure, water temperature, and submersion events.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
protocol CMWaterSubmersionManagerDelegate : NSObjectProtocol
```

## Mentioned in

- [Accessing submersion data](accessing-submersion-data.md)

## Overview

The system calls your delegate’s methods to provide updated data to your app. When the watch isn’t submerged, your app receives event, measurement, and error messages. However, the measurement updates include only surface pressure and submersion state data. After submersion, the measurement updates include depth and water pressure data. The watch also begins receiving water temperature updates.

> **Note**
>
>  The system calls all the delegate’s methods on an anonymous background queue. Typically, you need to dispatch this data to the main queue or pass it to a [`MainActor`](../swift/mainactor.md) object before updating the user interface.

The system sends measurement and temperature updates three times a second while the watch is submerged. When the watch is on the surface, the system provides updates at a slower rate, and may stop providing updates if the watch isn’t moving.

## Topics

### Receiving updates

- [`manager(_:didUpdate:)`](cmwatersubmersionmanagerdelegate/manager(__didupdate_)-6qux6~55c59f.md) — Tells the delegate when a water submersion event occurs.
- [`manager(_:didUpdate:)`](cmwatersubmersionmanagerdelegate/manager(__didupdate_)-7nhjb~b5e963.md) — Provides the delegate with a new set of pressure and depth measurements.
- [`manager(_:didUpdate:)`](cmwatersubmersionmanagerdelegate/manager(__didupdate_)-18wua~ea4ea1.md) — Provides the delegate with updated water temperature data.
- [`manager(_:errorOccurred:)`](cmwatersubmersionmanagerdelegate/manager(__erroroccurred_)~0ab098.md) — Tells the delegate when an error occurs.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Water submersion

- [Accessing submersion data](accessing-submersion-data.md) — Use a water-submersion manager to receive water pressure, temperature, and depth data on Apple Watch Ultra.
- [`CMWaterSubmersionManager`](cmwatersubmersionmanager.md) — An object for managing the collection of pressure and temperature data during submersion.
- [`CMWaterSubmersionEvent`](cmwatersubmersionevent.md) — An event indicating that the device’s submersion state has changed.
- [`CMWaterSubmersionMeasurement`](cmwatersubmersionmeasurement.md) — An update that contains data about the pressure and depth.
- [`CMWaterTemperature`](cmwatertemperature.md) — An update that contains data about the water temperature.
