---
title: "CMSensorRecorder"
path: /documentation/coremotion/cmsensorrecorder
url: https://developer.apple.com/documentation/coremotion/cmsensorrecorder
kind: class
module: Core Motion
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, watchOS 2.0+"
---

# CMSensorRecorder

*Class*

An object that gathers and retrieves accelerometer data from a device.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, watchOS 2.0+

```swift
class CMSensorRecorder
```

## Mentioned in

- [Getting movement disorder symptom data](getting-movement-disorder-symptom-data.md)

## Overview

Use a sensor recorder to initiate the gathering of accelerometer data. Later, use the sensor recorder to fetch the recorded data so you can analyze it. You might use the recorded data to assess specific types of motion and incorporate the results into your app.

To use a sensor recorder, create an instance of this class and call the [`recordAccelerometer(forDuration:)`](cmsensorrecorder/recordaccelerometer(forduration_)~c1dad9.md) method to begin recording data. You do not need to stop the recording process explicitly. The system stops recording automatically when the specified time expires and no other apps extend the recording time. The following example shows how to record 20 minutes worth of accelerometer data:

**Swift**

```swift
if CMSensorRecorder.isAccelerometerRecordingAvailable() {
    let recorder = CMSensorRecorder()
    recorder.recordAccelerometerForDuration(20 * 60)  // Record for 20 minutes
}
```

**Objective-C**

```objc
if ([CMSensorRecorder isAccelerometerRecordingAvailable]) {
   CMSensorRecorder* recorder = [[CMSensorRecorder alloc] init];
   [recorder recordAccelerometerForDuration:(20 * 60)]; // Record for 20 minutes
}
```

> **Important**
>
>  To use this API, you must include the [`NSMotionUsageDescription`](../bundleresources/information-property-list/nsmotionusagedescription.md) key in your app’s `Info.plist` file and provide a usage description string for this key. The usage description appears in the prompt that the user must accept the first time the system asks the user to access motion data for your app. If you don’t include a usage description string, your app crashes when you call this API.

## Topics

### Checking the Availability of Sensor Recording

- [`isAccelerometerRecordingAvailable()`](cmsensorrecorder/isaccelerometerrecordingavailable().md) — Returns a Boolean value indicating whether accelerometer recording is supported on the current device.
- [`authorizationStatus()`](cmsensorrecorder/authorizationstatus().md) — Returns a value indicating whether the app is authorized to record sensor data.
- [`CMAuthorizationStatus`](cmauthorizationstatus.md) — The authorization status for motion-related features.
- [`isAuthorizedForRecording()`](cmsensorrecorder/isauthorizedforrecording().md) — Returns a Boolean value indicating whether the app is authorized to record sensor data. *(deprecated)*

### Recording Accelerometer Data

- [`recordAccelerometer(forDuration:)`](cmsensorrecorder/recordaccelerometer(forduration_)~c1dad9.md) — Begins recording accelerometer data for the specified period of time.

### Retrieving Past Accelerometer Data

- [`accelerometerData(from:to:)`](cmsensorrecorder/accelerometerdata(from_to_)~ebac55.md) — Retrieves the accelerometer data collected between the specified dates.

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

### Accelerometers

- [Getting raw accelerometer events](getting-raw-accelerometer-events.md) — Retrieve data from the onboard accelerometers.
- [`CMAccelerometerData`](cmaccelerometerdata.md) — A data sample from the device’s three accelerometers.
- [`CMRecordedAccelerometerData`](cmrecordedaccelerometerdata.md) — A single piece of accelerometer data that was recorded by the device.
- [`CMSensorDataList`](cmsensordatalist.md) — A list of the accelerometer data recorded by the system.
