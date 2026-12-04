---
title: "CMMotionManager"
path: /documentation/coremotion/cmmotionmanager
url: https://developer.apple.com/documentation/coremotion/cmmotionmanager
kind: class
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 2.0+"
---

# CMMotionManager

*Class*

The object for starting and managing motion services.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 2.0+

```swift
class CMMotionManager
```

## Mentioned in

- [Getting raw accelerometer events](getting-raw-accelerometer-events.md)
- [Getting raw gyroscope events](getting-raw-gyroscope-events.md)
- [Getting processed device-motion data](getting-processed-device-motion-data.md)

## Overview

Use a [`CMMotionManager`](cmmotionmanager.md) object to start the services that report movement detected by the device’s onboard sensors. Use this object to receive four types of motion data:

- **Accelerometer data**, indicating the instantaneous acceleration of the device in three dimensional space.
- **Gyroscope data**, indicating the instantaneous rotation around the device’s three primary axes.
- **Magnetometer data**, indicating the device’s orientation relative to Earth’s magnetic field.
- **Device-motion data**, indicating key motion-related attributes such as the device’s user-initiated acceleration, its attitude, rotation rates, orientation relative to calibrated magnetic fields, and orientation relative to gravity. Core Motion’s sensor fusion algorithms provide this data.

The processed device-motion data gives the device’s attitude, rotation rate, calibrated magnetic fields, the direction of gravity, and the amount of acceleration the user contributes to the device.

> **Important**
>
>  Create only one [`CMMotionManager`](cmmotionmanager.md) object for your app. Multiple instances of this class can affect the rate at which the system receives data from the accelerometer and gyroscope.

You can receive live sensor data at a specified update interval, or you can let the sensors collect data and store it for retrieval later. With both of these approaches,  call the appropriate stop method ([`stopAccelerometerUpdates()`](cmmotionmanager/stopaccelerometerupdates().md), [`stopGyroUpdates()`](cmmotionmanager/stopgyroupdates().md), [`stopMagnetometerUpdates()`](cmmotionmanager/stopmagnetometerupdates().md), and [`stopDeviceMotionUpdates()`](cmmotionmanager/stopdevicemotionupdates().md)) when you no longer need the data.

### Receive regular motion updates

To receive motion data at specific intervals, the app calls a start method that takes an operation queue (instance of [`OperationQueue`](../foundation/operationqueue.md)) and a block handler of a specific type for processing those updates.  The motion data is passed into the block handler. The frequency of updates is determined by the value of an interval property.

- **Accelerometer.** Set the [`accelerometerUpdateInterval`](cmmotionmanager/accelerometerupdateinterval.md) property to specify an update interval. Call  the [`startAccelerometerUpdates(to:withHandler:)`](cmmotionmanager/startaccelerometerupdates(to_withhandler_)~db1c0f.md) method, passing in a block of type [`CMAccelerometerHandler`](cmaccelerometerhandler.md). Accelerometer data is passed into the block as [`CMAccelerometerData`](cmaccelerometerdata.md) objects.
- **Gyroscope.** Set the [`gyroUpdateInterval`](cmmotionmanager/gyroupdateinterval.md) property to specify an update interval. Call  the [`startGyroUpdates(to:withHandler:)`](cmmotionmanager/startgyroupdates(to_withhandler_)~2fdd55.md) method, passing in a block of type [`CMGyroHandler`](cmgyrohandler.md). Rotation-rate data is passed into the block as [`CMGyroData`](cmgyrodata.md) objects.
- **Magnetometer.** Set the [`magnetometerUpdateInterval`](cmmotionmanager/magnetometerupdateinterval.md) property to specify an update interval. Call the [`startMagnetometerUpdates(to:withHandler:)`](cmmotionmanager/startmagnetometerupdates(to_withhandler_)~7b423c.md) method, passing a block of type [`CMMagnetometerHandler`](cmmagnetometerhandler.md). Magnetic-field data is passed into the block as [`CMMagnetometerData`](cmmagnetometerdata.md) objects.
- **Device motion.** Set the [`deviceMotionUpdateInterval`](cmmotionmanager/devicemotionupdateinterval.md) property to specify an update interval. Call the [`startDeviceMotionUpdates(using:)`](cmmotionmanager/startdevicemotionupdates(using_)~a7aac2.md)or [`startDeviceMotionUpdates(using:to:withHandler:)`](cmmotionmanager/startdevicemotionupdates(using_to_withhandler_)~d00b7b.md) or [`startDeviceMotionUpdates(to:withHandler:)`](cmmotionmanager/startdevicemotionupdates(to_withhandler_)~644de1.md) method, passing in a block of type [`CMDeviceMotionHandler`](cmdevicemotionhandler.md). With the former method, you can specify a reference frame to be used for the attitude estimates. Rotation-rate data is passed into the block as [`CMDeviceMotion`](cmdevicemotion.md) objects.

### Sample motion data periodically

To sample motion data periodically, start a motion service using a method that takes no parameters and periodically access the properties of the [`CMMotionManager`](cmmotionmanager.md). This approach is the recommended approach for apps such as games. Handling accelerometer data in a block introduces additional overhead, and most game apps are only interested in the latest sample of motion data when they render a frame.

- **Accelerometer.** Call [`startAccelerometerUpdates()`](cmmotionmanager/startaccelerometerupdates().md) to begin updates and periodically access [`CMAccelerometerData`](cmaccelerometerdata.md) objects by reading the [`accelerometerData`](cmmotionmanager/accelerometerdata.md) property.
- **Gyroscope.** Call [`startGyroUpdates()`](cmmotionmanager/startgyroupdates().md) to begin updates and periodically access [`CMGyroData`](cmgyrodata.md) objects by reading the [`gyroData`](cmmotionmanager/gyrodata.md) property.
- **Magnetometer.** Call [`startMagnetometerUpdates()`](cmmotionmanager/startmagnetometerupdates().md) to begin updates and periodically access [`CMMagnetometerData`](cmmagnetometerdata.md) objects by reading the [`magnetometerData`](cmmotionmanager/magnetometerdata.md) property.
- **Device motion.** Call the [`startDeviceMotionUpdates(using:)`](cmmotionmanager/startdevicemotionupdates(using_)~a7aac2.md) or [`startDeviceMotionUpdates()`](cmmotionmanager/startdevicemotionupdates().md) method to begin updates and periodically access [`CMDeviceMotion`](cmdevicemotion.md) objects by reading the [`deviceMotion`](cmmotionmanager/devicemotion.md) property. The [`startDeviceMotionUpdates(using:)`](cmmotionmanager/startdevicemotionupdates(using_)~a7aac2.md) method lets you specify a reference frame for the attitude estimates.

### Determine hardware availability and state

If a hardware feature (for example, a gyroscope) is not available on a device, calling a start method related to that feature has no effect. You can find out whether a hardware feature is available or active by checking the appropriate property; for example, for gyroscope data, you can check the value of the [`isGyroAvailable`](cmmotionmanager/isgyroavailable.md) or [`isGyroActive`](cmmotionmanager/isgyroactive.md) properties.

### Identify the coordinate axes of the device

To interpret accelerometer, gyroscope, or attitude information, you need to know the orientation of the device’s coordinate axes. The following illustration shows the positive x-axis, positive y-axis, and positive z-axis for motion-capable Apple devices.

![An illustration showing iPhone, iPad, Apple Watch, and Apple Vision Pro with labels representing the positive x-axis, positive y-axis, and positive z-axis on each device.](https://developer.apple.com/images/com.apple.coremotion/media-4302073@2x.png)

## Topics

### Determining the Availability of Services

- [`isDeviceMotionAvailable`](cmmotionmanager/isdevicemotionavailable.md) — A Boolean value that indicates whether the device-motion service is available on the device.
- [`isAccelerometerAvailable`](cmmotionmanager/isaccelerometeravailable.md) — A Boolean value that indicates whether an accelerometer is available on the device.
- [`isGyroAvailable`](cmmotionmanager/isgyroavailable.md) — A Boolean value that indicates whether a gyroscope is available on the device.
- [`isMagnetometerAvailable`](cmmotionmanager/ismagnetometeravailable.md) — A Boolean value that indicates whether a magnetometer is available on the device.

### Determining Which Services Are Active

- [`isDeviceMotionActive`](cmmotionmanager/isdevicemotionactive.md) — A Boolean value that determines whether the app is receiving updates from the device-motion service.
- [`isAccelerometerActive`](cmmotionmanager/isaccelerometeractive.md) — A Boolean value that indicates whether accelerometer updates are currently happening.
- [`isGyroActive`](cmmotionmanager/isgyroactive.md) — A Boolean value that determines whether gyroscope updates are currently happening.
- [`isMagnetometerActive`](cmmotionmanager/ismagnetometeractive.md) — A Boolean value that determines whether magnetometer updates are currently happening.

### Managing device motion updates

- [`deviceMotionBody`](cmmotionmanager/devicemotionbody.md) — A physical body or view that defines the coordinate system for device-motion data.
- [`showsDeviceMovementDisplay`](cmmotionmanager/showsdevicemovementdisplay.md) — Controls whether the device-movement display is shown.
- [`deviceMotionUpdateInterval`](cmmotionmanager/devicemotionupdateinterval.md) — The interval, in seconds, for providing device-motion updates to the block handler.
- [`startDeviceMotionUpdates(using:to:withHandler:)`](cmmotionmanager/startdevicemotionupdates(using_to_withhandler_)~d00b7b.md) — Starts device-motion updates on an operation queue and using a specified reference frame and block handler.
- [`startDeviceMotionUpdates(to:withHandler:)`](cmmotionmanager/startdevicemotionupdates(to_withhandler_)~644de1.md) — Starts device-motion updates on an operation queue and using a specified block handler.
- [`startDeviceMotionUpdates(using:)`](cmmotionmanager/startdevicemotionupdates(using_)~a7aac2.md) — Starts device-motion updates using a reference frame but without a block handler.
- [`startDeviceMotionUpdates()`](cmmotionmanager/startdevicemotionupdates().md) — Starts device-motion updates without a block handler.
- [`stopDeviceMotionUpdates()`](cmmotionmanager/stopdevicemotionupdates().md) — Stops device-motion updates.
- [`deviceMotion`](cmmotionmanager/devicemotion.md) — The latest sample of device-motion data.
- [`CMDeviceMotionHandler`](cmdevicemotionhandler.md) — The type of block callback for handling device-motion data.

### Managing Accelerometer Updates

- [`accelerometerUpdateInterval`](cmmotionmanager/accelerometerupdateinterval.md) — The interval, in seconds, for providing accelerometer updates to the block handler.
- [`startAccelerometerUpdates(to:withHandler:)`](cmmotionmanager/startaccelerometerupdates(to_withhandler_)~db1c0f.md) — Starts accelerometer updates on an operation queue and with a specified handler.
- [`startAccelerometerUpdates()`](cmmotionmanager/startaccelerometerupdates().md) — Starts accelerometer updates without a handler.
- [`stopAccelerometerUpdates()`](cmmotionmanager/stopaccelerometerupdates().md) — Stops accelerometer updates.
- [`accelerometerData`](cmmotionmanager/accelerometerdata.md) — The latest sample of accelerometer data.
- [`CMAccelerometerHandler`](cmaccelerometerhandler.md) — The type of block callback for handling accelerometer data.

### Managing Gyroscope Updates

- [`gyroUpdateInterval`](cmmotionmanager/gyroupdateinterval.md) — The interval, in seconds, for providing gyroscope updates to the block handler.
- [`startGyroUpdates(to:withHandler:)`](cmmotionmanager/startgyroupdates(to_withhandler_)~2fdd55.md) — Starts gyroscope updates on an operation queue and with a specified handler.
- [`startGyroUpdates()`](cmmotionmanager/startgyroupdates().md) — Starts gyroscope updates without a handler.
- [`stopGyroUpdates()`](cmmotionmanager/stopgyroupdates().md) — Stops gyroscope updates.
- [`gyroData`](cmmotionmanager/gyrodata.md) — The latest sample of gyroscope data.
- [`CMGyroHandler`](cmgyrohandler.md) — The type of block callback for handling gyroscope data.

### Managing Magnetometer Updates

- [`magnetometerUpdateInterval`](cmmotionmanager/magnetometerupdateinterval.md) — The interval, in seconds, at which the system delivers magnetometer data to the block handler.
- [`startMagnetometerUpdates(to:withHandler:)`](cmmotionmanager/startmagnetometerupdates(to_withhandler_)~7b423c.md) — Starts magnetometer updates on an operation queue and with a specified handler.
- [`startMagnetometerUpdates()`](cmmotionmanager/startmagnetometerupdates().md) — Starts magnetometer updates without a block handler.
- [`stopMagnetometerUpdates()`](cmmotionmanager/stopmagnetometerupdates().md) — Stops magnetometer updates.
- [`magnetometerData`](cmmotionmanager/magnetometerdata.md) — The latest sample of magnetometer data.
- [`CMMagnetometerHandler`](cmmagnetometerhandler.md) — The type of block callback for handling magnetometer data.

### Accessing Attitude Reference Frames

- [`attitudeReferenceFrame`](cmmotionmanager/attitudereferenceframe.md) — Returns either the reference frame currently being used or the default attitude reference frame.
- [`availableAttitudeReferenceFrames()`](cmmotionmanager/availableattitudereferenceframes().md) — Returns a bitmask of the available reference frames for reporting the attitude of the current device.

### Understanding Errors

- [`CMErrorDomain`](cmerrordomain.md) — The error domain for Core Motion.
- [`CMError`](cmerror.md) — Defines motion errors.

### Type Properties

- [`authorizationStatus`](cmmotionmanager/authorizationstatus.md)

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

### Essentials

- [Core Motion updates](../updates/coremotion.md) — Learn about important changes to Core Motion.
