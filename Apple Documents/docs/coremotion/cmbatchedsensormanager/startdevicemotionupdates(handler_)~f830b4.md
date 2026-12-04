---
title: "startDeviceMotionUpdates(handler:)"
path: /documentation/coremotion/cmbatchedsensormanager/startdevicemotionupdates(handler:)
url: https://developer.apple.com/documentation/coremotion/cmbatchedsensormanager/startdevicemotionupdates(handler:)
kind: method
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, visionOS 1.0+, watchOS 10.0+"
---

# startDeviceMotionUpdates(handler:)

*Instance Method*

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, visionOS 1.0+, watchOS 10.0+

```swift
func startDeviceMotionUpdates(handler: @escaping ([CMDeviceMotion]?, (any Error)?) -> Void)
```

## See Also

### Collecting device-motion data

- [`startDeviceMotionUpdates()`](startdevicemotionupdates().md)
- [`stopDeviceMotionUpdates()`](stopdevicemotionupdates().md)
- [`deviceMotionBatch`](devicemotionbatch.md)
- [`deviceMotionUpdates()`](devicemotionupdates().md)
- [`CMBatchedSensorManager.DeviceMotionUpdates`](devicemotionupdates.md)
- [`isDeviceMotionActive`](isdevicemotionactive.md)
