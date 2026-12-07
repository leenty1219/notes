---
title: "isPrimaryConstituentDeviceSwitchingBehaviorLockedWithDeviceSupported"
path: /documentation/avfoundation/avcapturedevice/isprimaryconstituentdeviceswitchingbehaviorlockedwithdevicesupported
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/isprimaryconstituentdeviceswitchingbehaviorlockedwithdevicesupported
kind: property
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+"
---

# isPrimaryConstituentDeviceSwitchingBehaviorLockedWithDeviceSupported

*Instance Property*

Whether locking to a particular primary constituent device is supported.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+

```swift
var isPrimaryConstituentDeviceSwitchingBehaviorLockedWithDeviceSupported: Bool { get }
```

## Discussion

This property returns `true` if [`setPrimaryConstituentDeviceSwitchingBehaviorLockedWith(_:)`](setprimaryconstituentdeviceswitchingbehaviorlockedwith(__)~27b863.md) is supported.
