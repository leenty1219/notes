---
title: "HKDevice"
path: /documentation/healthkit/hkdevice
url: https://developer.apple.com/documentation/healthkit/hkdevice
kind: class
module: HealthKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKDevice

*Class*

A device that generates data for HealthKit.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
class HKDevice
```

## Mentioned in

- [About the HealthKit framework](about-the-healthkit-framework.md)

## Overview

Devices include Apple Watch, iPhone, and any other health or fitness peripherals that produce the sample data stored in HealthKit. Device objects are immutable: You set the device’s properties when you create the [`HKDevice`](hkdevice.md) object, and they cannot change.

## Topics

### Creating Device Objects

- [`init(name:manufacturer:model:hardwareVersion:firmwareVersion:softwareVersion:localIdentifier:udiDeviceIdentifier:)`](hkdevice/init(name_manufacturer_model_hardwareversion_firmwareversion_softwareversion_localidentifier_udideviceidentifier_)-3663q~69d05d.md) — Initializes a new device object.
- [`local()`](hkdevice/local().md) — returns a device object that represents the current device.

### Accessing Data About a Device

- [`udiDeviceIdentifier`](hkdevice/udideviceidentifier.md) — The device identifier portion of the US Food and Drug Administration’s Unique Device Identifier (UDI).
- [`firmwareVersion`](hkdevice/firmwareversion.md) — An arbitrary string representing the current version of the firmware running on the device.
- [`hardwareVersion`](hkdevice/hardwareversion.md) — An arbitrary string representing the hardware version of the device.
- [`localIdentifier`](hkdevice/localidentifier.md) — An identifier that uniquely identifies the device object on the hardware running this code.
- [`manufacturer`](hkdevice/manufacturer.md) — A string representing the device’s manufacturer.
- [`model`](hkdevice/model.md) — A string representing the device’s model.
- [`name`](hkdevice/name.md) — The user-facing name for the device.
- [`softwareVersion`](hkdevice/softwareversion.md) — An arbitrary string representing the version of the software running on the device.

### Initializers

- [`init(coder:)`](hkdevice/init(coder_)~4dd5ba.md)
- [`init(name:manufacturer:model:hardwareVersion:firmwareVersion:softwareVersion:localIdentifier:UDIDeviceIdentifier:)`](hkdevice/init(name_manufacturer_model_hardwareversion_firmwareversion_softwareversion_localidentifier_udideviceidentifier_)-6cari~f82760.md)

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
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Sources and devices

- [`HKSourceQueryDescriptor`](hksourcequerydescriptor.md) — A query interface that uses Swift concurrency to read the apps and devices that produced the matching samples.
- [`HKSourceRevision`](hksourcerevision.md) — An object indicating the source of a HealthKit sample.
- [`HKSource`](hksource.md) — An object indicating the app or device that created a HealthKit sample
- [`HKSourceQuery`](hksourcequery.md) — A query that returns a list of sources, such as apps and devices, that have saved matching queries to the HealthKit store.
