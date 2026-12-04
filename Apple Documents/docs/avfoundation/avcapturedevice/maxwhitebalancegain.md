---
title: "maxWhiteBalanceGain"
path: /documentation/avfoundation/avcapturedevice/maxwhitebalancegain
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/maxwhitebalancegain
kind: property
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# maxWhiteBalanceGain

*Instance Property*

The maximum supported value to which you can set a color channel.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var maxWhiteBalanceGain: Float { get }
```

## Discussion

This property doesn’t change for the life of the object.

## See Also

### Inspecting gain levels

- [`deviceWhiteBalanceGains`](devicewhitebalancegains.md) — The current device-specific RGB white balance gain values in use.
- [`grayWorldDeviceWhiteBalanceGains`](grayworlddevicewhitebalancegains.md) — The current device-specific white balance values required for a neutral gray white point.
