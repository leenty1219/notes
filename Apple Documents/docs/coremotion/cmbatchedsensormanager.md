---
title: "CMBatchedSensorManager"
path: /documentation/coremotion/cmbatchedsensormanager
url: https://developer.apple.com/documentation/coremotion/cmbatchedsensormanager
kind: class
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, visionOS 1.0+, watchOS 10.0+"
---

# CMBatchedSensorManager

*Class*

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, visionOS 1.0+, watchOS 10.0+

```swift
class CMBatchedSensorManager
```

## Mentioned in

- [Getting processed device-motion data](getting-processed-device-motion-data.md)

## Topics

### Determining authorization and availability

- [`authorizationStatus`](cmbatchedsensormanager/authorizationstatus.md)
- [`isAccelerometerSupported`](cmbatchedsensormanager/isaccelerometersupported.md)
- [`isDeviceMotionSupported`](cmbatchedsensormanager/isdevicemotionsupported.md)

### Configuring the update frequency

- [`deviceMotionDataFrequency`](cmbatchedsensormanager/devicemotiondatafrequency.md)
- [`accelerometerDataFrequency`](cmbatchedsensormanager/accelerometerdatafrequency.md)

### Collecting device-motion data

- [`startDeviceMotionUpdates()`](cmbatchedsensormanager/startdevicemotionupdates().md)
- [`startDeviceMotionUpdates(handler:)`](cmbatchedsensormanager/startdevicemotionupdates(handler_)~f830b4.md)
- [`stopDeviceMotionUpdates()`](cmbatchedsensormanager/stopdevicemotionupdates().md)
- [`deviceMotionBatch`](cmbatchedsensormanager/devicemotionbatch.md)
- [`deviceMotionUpdates()`](cmbatchedsensormanager/devicemotionupdates().md)
- [`CMBatchedSensorManager.DeviceMotionUpdates`](cmbatchedsensormanager/devicemotionupdates.md)
- [`isDeviceMotionActive`](cmbatchedsensormanager/isdevicemotionactive.md)

### Collecting accelerometer data

- [`startAccelerometerUpdates()`](cmbatchedsensormanager/startaccelerometerupdates().md)
- [`startAccelerometerUpdates(handler:)`](cmbatchedsensormanager/startaccelerometerupdates(handler_)~1eb074.md)
- [`stopAccelerometerUpdates()`](cmbatchedsensormanager/stopaccelerometerupdates().md)
- [`accelerometerBatch`](cmbatchedsensormanager/accelerometerbatch.md)
- [`accelerometerUpdates()`](cmbatchedsensormanager/accelerometerupdates().md)
- [`CMBatchedSensorManager.AccelerometerUpdates`](cmbatchedsensormanager/accelerometerupdates.md)
- [`isAccelerometerActive`](cmbatchedsensormanager/isaccelerometeractive.md)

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
