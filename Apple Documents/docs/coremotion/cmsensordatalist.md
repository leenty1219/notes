---
title: "CMSensorDataList"
path: /documentation/coremotion/cmsensordatalist
url: https://developer.apple.com/documentation/coremotion/cmsensordatalist
kind: class
module: Core Motion
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, watchOS 2.0+"
---

# CMSensorDataList

*Class*

A list of the accelerometer data recorded by the system.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, watchOS 2.0+

```swift
class CMSensorDataList
```

## Overview

You do not create instances of this class directly. Instead, you receive one as the result of a query for accelerometer data from a [`CMSensorRecorder`](cmsensorrecorder.md) object.

You use a sensor data list object to enumerate over the accelerometer data as shown in the following example:

```objc
-(void)processSamplesFromDate:(NSDate*)start toDate:(NSDate)end {
   CMSensorRecorder* recorder = [[CMSensorRecorder alloc] init];
   CMSensorDataList* list = [recorder accelerometerDataFrom:start to:end];
 
   for (CMRecordedAccelerometerData* data in list) {
      // Process the data.
      NSLog(@"Sample: (%f, %f, %f)", data.acceleration.x,
              data.acceleration.y, data.acceleration.z);
   }
}
```

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSFastEnumeration`](../foundation/nsfastenumeration.md) — A protocol that objects adopt to support fast enumeration.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Accelerometers

- [Getting raw accelerometer events](getting-raw-accelerometer-events.md) — Retrieve data from the onboard accelerometers.
- [`CMAccelerometerData`](cmaccelerometerdata.md) — A data sample from the device’s three accelerometers.
- [`CMRecordedAccelerometerData`](cmrecordedaccelerometerdata.md) — A single piece of accelerometer data that was recorded by the device.
- [`CMSensorRecorder`](cmsensorrecorder.md) — An object that gathers and retrieves accelerometer data from a device.
