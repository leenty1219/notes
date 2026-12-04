---
title: "isAuthorizedForRecording()"
path: /documentation/coremotion/cmsensorrecorder/isauthorizedforrecording()
url: https://developer.apple.com/documentation/coremotion/cmsensorrecorder/isauthorizedforrecording()
kind: method
module: Core Motion
platforms: "iOS 9.0+ (deprecated 11.0), iPadOS 9.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), watchOS 2.0+ (deprecated 4.0)"
---

# isAuthorizedForRecording()

*Type Method*

Returns a Boolean value indicating whether the app is authorized to record sensor data.

**Availability:** iOS 9.0+ (deprecated 11.0), iPadOS 9.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), watchOS 2.0+ (deprecated 4.0)

```swift
class func isAuthorizedForRecording() -> Bool
```

## Return Value

[`true`](../../swift/true.md) if the app is authorized to record sensor data or [`false`](../../swift/false.md) if it is not.

## See Also

### Checking the Availability of Sensor Recording

- [`isAccelerometerRecordingAvailable()`](isaccelerometerrecordingavailable().md) — Returns a Boolean value indicating whether accelerometer recording is supported on the current device.
- [`authorizationStatus()`](authorizationstatus().md) — Returns a value indicating whether the app is authorized to record sensor data.
- [`CMAuthorizationStatus`](../cmauthorizationstatus.md) — The authorization status for motion-related features.
