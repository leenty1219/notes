---
title: "primaryConstituentDeviceRestrictedSwitchingBehaviorConditionsForRecording"
path: /documentation/avfoundation/avcapturemoviefileoutput/primaryconstituentdevicerestrictedswitchingbehaviorconditionsforrecording
url: https://developer.apple.com/documentation/avfoundation/avcapturemoviefileoutput/primaryconstituentdevicerestrictedswitchingbehaviorconditionsforrecording
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 17.0+"
---

# primaryConstituentDeviceRestrictedSwitchingBehaviorConditionsForRecording

*Instance Property*

The conditions during which camera switching may occur while recording.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 17.0+

```swift
var primaryConstituentDeviceRestrictedSwitchingBehaviorConditionsForRecording: AVCaptureDevice.PrimaryConstituentDeviceRestrictedSwitchingBehaviorConditions { get }
```

## Discussion

The default conditions include [`videoZoomChanged`](../avcapturedevice/primaryconstituentdevicerestrictedswitchingbehaviorconditions-swift.struct/videozoomchanged.md), [`focusModeChanged`](../avcapturedevice/primaryconstituentdevicerestrictedswitchingbehaviorconditions-swift.struct/focusmodechanged.md), and [`exposureModeChanged`](../avcapturedevice/primaryconstituentdevicerestrictedswitchingbehaviorconditions-swift.struct/exposuremodechanged.md).

This property is key-value observable.

## See Also

### Restricting camera switching

- [`isPrimaryConstituentDeviceSwitchingBehaviorForRecordingEnabled`](isprimaryconstituentdeviceswitchingbehaviorforrecordingenabled.md) — A Boolean value that indicates whether to restrict constituent device switching behavior during recording.
- [`setPrimaryConstituentDeviceSwitchingBehaviorForRecording(_:restrictedSwitchingBehaviorConditions:)`](setprimaryconstituentdeviceswitchingbehaviorforrecording(__restrictedswitchingbehaviorconditions_)~94415e.md) — Sets the camera switching behavior to use during recording.
- [`primaryConstituentDeviceSwitchingBehaviorForRecording`](primaryconstituentdeviceswitchingbehaviorforrecording.md) — The camera switching behavior to use for recording.
