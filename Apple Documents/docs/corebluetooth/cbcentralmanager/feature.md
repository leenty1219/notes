---
title: "CBCentralManager.Feature"
path: /documentation/corebluetooth/cbcentralmanager/feature
url: https://developer.apple.com/documentation/corebluetooth/cbcentralmanager/feature
kind: struct
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# CBCentralManager.Feature

*Structure*

An option set of device-specific features.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
struct Feature
```

## Topics

### Creating a Central Manager Feature Instance

- [`init(rawValue:)`](feature/init(rawvalue_)~856649.md) — Creates a central manager feature instance.

### Extended Scan Features

- [`extendedScanAndConnect`](feature/extendedscanandconnect.md) — The hardware supports extended scans and enhanced connection creation.

### Type Properties

- [`channelSounding`](feature/channelsounding.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Inspecting Feature Support

- [`supports(_:)`](supports(__)~fce470.md) — Returns a Boolean that indicates whether the device supports a specific set of features.
