---
title: "isAccelerometerRecordingAvailable()"
path: /documentation/coremotion/cmsensorrecorder/isaccelerometerrecordingavailable()
url: https://developer.apple.com/documentation/coremotion/cmsensorrecorder/isaccelerometerrecordingavailable()
kind: method
module: Core Motion
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, watchOS 2.0+"
---

# isAccelerometerRecordingAvailable()

*Type Method*

Returns a Boolean value indicating whether accelerometer recording is supported on the current device.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, watchOS 2.0+

```swift
class func isAccelerometerRecordingAvailable() -> Bool
```

## Return Value

[`true`](../../swift/true.md) if accelerometer recording is available or [`false`](../../swift/false.md) if it is not.

## Discussion

Call this method before trying to record or retrieve any accelerometer data using the methods of this class. Accelerometer data recording is not supported on all devices.

## See Also

### Checking the Availability of Sensor Recording

- [`authorizationStatus()`](authorizationstatus().md) — Returns a value indicating whether the app is authorized to record sensor data.
- [`CMAuthorizationStatus`](../cmauthorizationstatus.md) — The authorization status for motion-related features.
- [`isAuthorizedForRecording()`](isauthorizedforrecording().md) — Returns a Boolean value indicating whether the app is authorized to record sensor data. *(deprecated)*
