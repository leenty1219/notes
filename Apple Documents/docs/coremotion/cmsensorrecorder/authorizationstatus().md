---
title: "authorizationStatus()"
path: /documentation/coremotion/cmsensorrecorder/authorizationstatus()
url: https://developer.apple.com/documentation/coremotion/cmsensorrecorder/authorizationstatus()
kind: method
module: Core Motion
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, watchOS 4.0+"
---

# authorizationStatus()

*Type Method*

Returns a value indicating whether the app is authorized to record sensor data.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, watchOS 4.0+

```swift
class func authorizationStatus() -> CMAuthorizationStatus
```

## See Also

### Checking the Availability of Sensor Recording

- [`isAccelerometerRecordingAvailable()`](isaccelerometerrecordingavailable().md) — Returns a Boolean value indicating whether accelerometer recording is supported on the current device.
- [`CMAuthorizationStatus`](../cmauthorizationstatus.md) — The authorization status for motion-related features.
- [`isAuthorizedForRecording()`](isauthorizedforrecording().md) — Returns a Boolean value indicating whether the app is authorized to record sensor data. *(deprecated)*
