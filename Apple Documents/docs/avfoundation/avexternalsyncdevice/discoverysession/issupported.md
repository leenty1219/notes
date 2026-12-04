---
title: "isSupported"
path: /documentation/avfoundation/avexternalsyncdevice/discoverysession/issupported
url: https://developer.apple.com/documentation/avfoundation/avexternalsyncdevice/discoverysession/issupported
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# isSupported

*Type Property*

Whether external sync devices are supported by this device.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
class var isSupported: Bool { get }
```

## Discussion

A value of `true` indicates that external sync devices are supported while `false` indicates they are not.

## See Also

### Accessing the shared instance

- [`shared`](shared.md) — The singleton instance of the external sync source device discovery session.
