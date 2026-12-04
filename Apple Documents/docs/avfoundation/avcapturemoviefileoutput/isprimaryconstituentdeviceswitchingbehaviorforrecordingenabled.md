---
title: "isPrimaryConstituentDeviceSwitchingBehaviorForRecordingEnabled"
path: /documentation/avfoundation/avcapturemoviefileoutput/isprimaryconstituentdeviceswitchingbehaviorforrecordingenabled
url: https://developer.apple.com/documentation/avfoundation/avcapturemoviefileoutput/isprimaryconstituentdeviceswitchingbehaviorforrecordingenabled
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 17.0+"
---

# isPrimaryConstituentDeviceSwitchingBehaviorForRecordingEnabled

*Instance Property*

A Boolean value that indicates whether to restrict constituent device switching behavior during recording.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 17.0+

```swift
var isPrimaryConstituentDeviceSwitchingBehaviorForRecordingEnabled: Bool { get set }
```

## Discussion

Use this property to enable camera switching restrictions when recording movies. You set restrictions by calling the output’s [`setPrimaryConstituentDeviceSwitchingBehaviorForRecording(_:restrictedSwitchingBehaviorConditions:)`](setprimaryconstituentdeviceswitchingbehaviorforrecording(__restrictedswitchingbehaviorconditions_)~94415e.md) method. The restrictions take effect when you start recording, and revert to the behavior set by the capture device’s [`primaryConstituentDeviceSwitchingBehavior`](../avcapturedevice/primaryconstituentdeviceswitchingbehavior-swift.property.md) when you stop recording.

By default, this property is [`true`](../../swift/true.md) when connected to a capture device that supports constituent device switching.

## See Also

### Restricting camera switching

- [`setPrimaryConstituentDeviceSwitchingBehaviorForRecording(_:restrictedSwitchingBehaviorConditions:)`](setprimaryconstituentdeviceswitchingbehaviorforrecording(__restrictedswitchingbehaviorconditions_)~94415e.md) — Sets the camera switching behavior to use during recording.
- [`primaryConstituentDeviceSwitchingBehaviorForRecording`](primaryconstituentdeviceswitchingbehaviorforrecording.md) — The camera switching behavior to use for recording.
- [`primaryConstituentDeviceRestrictedSwitchingBehaviorConditionsForRecording`](primaryconstituentdevicerestrictedswitchingbehaviorconditionsforrecording.md) — The conditions during which camera switching may occur while recording.
