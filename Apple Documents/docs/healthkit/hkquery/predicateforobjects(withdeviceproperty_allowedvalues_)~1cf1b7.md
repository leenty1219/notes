---
title: "predicateForObjects(withDeviceProperty:allowedValues:)"
path: /documentation/healthkit/hkquery/predicateforobjects(withdeviceproperty:allowedvalues:)
url: https://developer.apple.com/documentation/healthkit/hkquery/predicateforobjects(withdeviceproperty:allowedvalues:)
kind: method
module: HealthKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# predicateForObjects(withDeviceProperty:allowedValues:)

*Type Method*

Returns a predicate that matches all objects created by devices with the specified properties.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func predicateForObjects(withDeviceProperty key: String, allowedValues: Set<String>) -> NSPredicate
```

## Parameters

- `key`: A string specifying the device’s property. For a list of valid keys, see Valid Device Property Keys.
- `allowedValues`: A set of strings. These strings represent the target property values.

## Return Value

A predicate that matches all objects created by a device whose specified property matches one of the allowed values.

## Discussion

Use this convenience method to create a predicate that finds all the objects saved by matching devices. These predicates let you match multiple values for a single property. For example, you can create a single predicate that matches a number of different `manufacturer` values.

The following sample shows how to create a predicate that matches a list of device model names.

**Swift**

```swift
let fromDevices = HKQuery.predicateForObjectsWithDeviceProperty(HKDevicePropertyKeyModel, allowedValues:modelNames)
```

**Objective-C**

```objc
NSPredicate *fromDevices = [HKQuery predicateForObjectsWithDeviceProperty:HKDevicePropertyKeyModel allowedValues:modelNames];
```

## Topics

### Valid Device Property Keys

- [`HKDevicePropertyKeyName`](../hkdevicepropertykeyname.md) — The device’s name.
- [`HKDevicePropertyKeyManufacturer`](../hkdevicepropertykeymanufacturer.md) — The device’s manufacturer.
- [`HKDevicePropertyKeyModel`](../hkdevicepropertykeymodel.md) — The device’s model.
- [`HKDevicePropertyKeyHardwareVersion`](../hkdevicepropertykeyhardwareversion.md) — The device’s hardware version.
- [`HKDevicePropertyKeyFirmwareVersion`](../hkdevicepropertykeyfirmwareversion.md) — The device’s firmware version.
- [`HKDevicePropertyKeySoftwareVersion`](../hkdevicepropertykeysoftwareversion.md) — The device’s software version.
- [`HKDevicePropertyKeyLocalIdentifier`](../hkdevicepropertykeylocalidentifier.md) — A unique identifier for the device on the hardware running the app. For more information, see [`localIdentifier`](../hkdevice/localidentifier.md).
- [`HKDevicePropertyKeyUDIDeviceIdentifier`](../hkdevicepropertykeyudideviceidentifier.md) — The device’s UDI Device Identifier.

## See Also

### Creating object predicates

- [`predicateForObject(with:)`](predicateforobject(with_)~d7f930.md) — Returns a predicate that matches an object with the specified universally unique identifier (UUID).
- [`predicateForObjects(with:)`](predicateforobjects(with_)~2bd05b.md) — Returns a predicate that matches the objects with the specified  universally unique identifiers (UUIDs).
- [`predicateForObjects(from:)`](predicateforobjects(from_)-7j3p2~758742.md) — Returns a predicate that matches all the objects that were created by the provided source.
- [`predicateForObjects(from:)`](predicateforobjects(from_)-89b4t~b9d998.md) — Returns a predicate that matches all the objects that were created by any of the provided sources.
- [`predicateForObjects(from:)`](predicateforobjects(from_)-9h87f~4dfea2.md) — Returns a predicate that matches all the objects that were created by any of the provided devices.
- [`predicateForObjects(from:)`](predicateforobjects(from_)-1ar4g~26f41f.md) — Returns a predicate that matches all the objects that were created by any of the provided source revisions.
- [`predicateForObjects(withMetadataKey:)`](predicateforobjects(withmetadatakey_)~50c536.md) — Returns a predicate that matches any object whose metadata contains the provided key.
- [`predicateForObjects(withMetadataKey:allowedValues:)`](predicateforobjects(withmetadatakey_allowedvalues_)~0e555e.md) — Returns a predicate that matches objects based on the provided metadata key and an array of target values.
- [`predicateForObjects(withMetadataKey:operatorType:value:)`](predicateforobjects(withmetadatakey_operatortype_value_)~768736.md) — Returns a predicate that matches objects based on the provided metadata key, value, and operator.
- [`predicateForObjectsWithNoCorrelation()`](predicateforobjectswithnocorrelation().md) — Returns a predicate that matches all objects that are not associated with a HealthKit correlation.
