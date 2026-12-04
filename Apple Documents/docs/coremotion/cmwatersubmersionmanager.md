---
title: "CMWaterSubmersionManager"
path: /documentation/coremotion/cmwatersubmersionmanager
url: https://developer.apple.com/documentation/coremotion/cmwatersubmersionmanager
kind: class
module: Core Motion
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# CMWaterSubmersionManager

*Class*

An object for managing the collection of pressure and temperature data during submersion.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
class CMWaterSubmersionManager
```

## Mentioned in

- [Accessing submersion data](accessing-submersion-data.md)

## Overview

Use this class to receive live depth, water pressure, and water temperature data on Apple Watch Ultra.

Start by assigning a usage description using the [`NSMotionUsageDescription`](../bundleresources/information-property-list/nsmotionusagedescription.md) key in your app target’s information property list. You also need to include an entitlement to access the live submersion data.

To access data for dives with a maximum depth of 6 m, add the Shallow Depth and Pressure capability to your app. For more information, see [Adding capabilities to your app](../xcode/adding-capabilities-to-your-app.md).

To enable a maximum depth of 40 m, you must apply for the full Submerged Depth and Pressure entitlement. For more information, see [Express interest in the Submerged Depth and Pressure API](https://developer.apple.com/contact/request/submerged-depth-pressure-api/).

> **Note**
>
>  As the wearer approaches the maximum depth, the system sends a measurement with an [`CMWaterSubmersionMeasurement.DepthState.approachingMaxDepth`](cmwatersubmersionmeasurement/depthstate/approachingmaxdepth.md) submersion state. When they pass the maximum depth, it sends a [`CMWaterSubmersionMeasurement.DepthState.pastMaxDepth`](cmwatersubmersionmeasurement/depthstate/pastmaxdepth.md) state, and if they continue to descent past the maximum depth, it sends a [`CMWaterSubmersionMeasurement.DepthState.sensorDepthError`](cmwatersubmersionmeasurement/depthstate/sensordeptherror.md) state.

Next, check whether submersion data is available.

```swift
guard CMWaterSubmersionManager.waterSubmersionAvailable else {
    return false
}
```

If the [`waterSubmersionAvailable`](cmwatersubmersionmanager/watersubmersionavailable.md) property is [`true`](../swift/true.md), instantiate a [`CMWaterSubmersionManager`](cmwatersubmersionmanager.md) object and assign a delegate.

```swift
// Instantiate the submersion manager.
submersionManager = CMWaterSubmersionManager()


// Assign the submersion manager delegate.
submersionManager.delegate = self
```

Your delegate then begins receiving updates from the system. For more information, see [Accessing submersion data](accessing-submersion-data.md).

## Topics

### Setting the delegate

- [`delegate`](cmwatersubmersionmanager/delegate.md) — The object that receives updates about submersion data and events.

### Checking availability and authorization

- [`waterSubmersionAvailable`](cmwatersubmersionmanager/watersubmersionavailable.md) — A Boolean value indicating whether the current device supports the submersion manager.
- [`authorizationStatus`](cmwatersubmersionmanager/authorizationstatus.md) — A value indicating whether the app has user authorization to receive submersion data.

### Accessing the maximum depth

- [`maximumDepth`](cmwatersubmersionmanager/maximumdepth.md) — The maximum depth supported by the water submersion manager.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Water submersion

- [Accessing submersion data](accessing-submersion-data.md) — Use a water-submersion manager to receive water pressure, temperature, and depth data on Apple Watch Ultra.
- [`CMWaterSubmersionManagerDelegate`](cmwatersubmersionmanagerdelegate.md) — A delegate that receives updates about ambient pressure, water pressure, water temperature, and submersion events.
- [`CMWaterSubmersionEvent`](cmwatersubmersionevent.md) — An event indicating that the device’s submersion state has changed.
- [`CMWaterSubmersionMeasurement`](cmwatersubmersionmeasurement.md) — An update that contains data about the pressure and depth.
- [`CMWaterTemperature`](cmwatertemperature.md) — An update that contains data about the water temperature.
