---
title: "CMHeadphoneMotionManager"
path: /documentation/coremotion/cmheadphonemotionmanager
url: https://developer.apple.com/documentation/coremotion/cmheadphonemotionmanager
kind: class
module: Core Motion
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 14.0+, watchOS 7.0+"
---

# CMHeadphoneMotionManager

*Class*

An object that starts and manages headphone motion services.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 14.0+, watchOS 7.0+

```swift
class CMHeadphoneMotionManager
```

## Mentioned in

- [Getting processed device-motion data](getting-processed-device-motion-data.md)

## Overview

This class delivers headphone motion updates to your app. Use an instance of the manager to determine if the device supports motion, and to start and stop updates. Adopt the [`CMHeadphoneMotionManagerDelegate`](cmheadphonemotionmanagerdelegate.md) protocol to receive and respond to motion updates. Before using this class, check [`isDeviceMotionAvailable`](cmheadphonemotionmanager/isdevicemotionavailable.md) to make sure the feature is available.

> **Important**
>
>  In iOS and macOS, include the [`NSMotionUsageDescription`](../bundleresources/information-property-list/nsmotionusagedescription.md) key in your app’s `Info.plist` file. If this key is absent, the system crashes your app when you start device-motion updates.

### Identify the coordinate axes

To interpret attitude data, you need to know the orientation of the device’s coordinate axes. The following illustration shows the positive x-axis, positive y-axis, and positive z-axis for motion-capable Apple headphones.

![An illustration showing AirPods Max and AirPods Pro with labels representing the positive x-axis, positive y-axis, and positive z-axis on each device.](https://developer.apple.com/images/com.apple.coremotion/media-4302074@2x.png)

## Topics

### Checking Availability

- [`isDeviceMotionAvailable`](cmheadphonemotionmanager/isdevicemotionavailable.md) — A Boolean value that indicates whether the current device supports the headphone motion manager.
- [`isDeviceMotionActive`](cmheadphonemotionmanager/isdevicemotionactive.md) — A Boolean value that indicates whether the headphone motion manager is active.
- [`isConnectionStatusActive`](cmheadphonemotionmanager/isconnectionstatusactive.md)
- [`authorizationStatus()`](cmheadphonemotionmanager/authorizationstatus().md) — Returns the authorization status for monitoring headphone motion.

### Starting and Stopping Updates

- [`startDeviceMotionUpdates()`](cmheadphonemotionmanager/startdevicemotionupdates().md) — Starts device-motion updates.
- [`startDeviceMotionUpdates(to:withHandler:)`](cmheadphonemotionmanager/startdevicemotionupdates(to_withhandler_)~644de1.md) — Starts device-motion updates with a handler.
- [`startConnectionStatusUpdates()`](cmheadphonemotionmanager/startconnectionstatusupdates().md)
- [`stopDeviceMotionUpdates()`](cmheadphonemotionmanager/stopdevicemotionupdates().md) — Stops device-motion updates.
- [`stopConnectionStatusUpdates()`](cmheadphonemotionmanager/stopconnectionstatusupdates().md)

### Getting the Delegate

- [`delegate`](cmheadphonemotionmanager/delegate.md) — The object that receives headphone motion manager events.
- [`CMHeadphoneMotionManagerDelegate`](cmheadphonemotionmanagerdelegate.md) — A set of methods that defines an interface for connecting and disconnecting headphones.

### Getting Device-Motion Information

- [`deviceMotion`](cmheadphonemotionmanager/devicemotion.md) — The latest device-motion data.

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

### Device motion

- [Getting processed device-motion data](getting-processed-device-motion-data.md) — Retrieve motion data that the system processed to remove environmental bias, such as the effects of gravity.
- [`CMDeviceMotion`](cmdevicemotion.md) — Encapsulated measurements of the attitude, rotation rate, and acceleration of a device.
- [`CMAttitude`](cmattitude.md) — The device’s orientation relative to a known frame of reference at a point in time.
- [`CMAttitudeReferenceFrame`](cmattitudereferenceframe.md) — Constants that indicate the frame of reference for attitude-related motion data.
- [`CMBodyIdentifiable`](cmbodyidentifiable.md) — A type that identifies a physical body or view for device-motion calculations.
