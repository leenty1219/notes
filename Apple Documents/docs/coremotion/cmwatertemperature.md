---
title: "CMWaterTemperature"
path: /documentation/coremotion/cmwatertemperature
url: https://developer.apple.com/documentation/coremotion/cmwatertemperature
kind: class
module: Core Motion
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# CMWaterTemperature

*Class*

An update that contains data about the water temperature.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
class CMWaterTemperature
```

## Topics

### Accessing the data

- [`date`](cmwatertemperature/date.md) — The time and date when the system recorded the measurements.
- [`temperature`](cmwatertemperature/temperature.md) — The water temperature.
- [`temperatureUncertainty`](cmwatertemperature/temperatureuncertainty.md) — The amount of uncertainty in the measurement of the water temperature.

### Initializers

- [`init(coder:)`](cmwatertemperature/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Water submersion

- [Accessing submersion data](accessing-submersion-data.md) — Use a water-submersion manager to receive water pressure, temperature, and depth data on Apple Watch Ultra.
- [`CMWaterSubmersionManager`](cmwatersubmersionmanager.md) — An object for managing the collection of pressure and temperature data during submersion.
- [`CMWaterSubmersionManagerDelegate`](cmwatersubmersionmanagerdelegate.md) — A delegate that receives updates about ambient pressure, water pressure, water temperature, and submersion events.
- [`CMWaterSubmersionEvent`](cmwatersubmersionevent.md) — An event indicating that the device’s submersion state has changed.
- [`CMWaterSubmersionMeasurement`](cmwatersubmersionmeasurement.md) — An update that contains data about the pressure and depth.
