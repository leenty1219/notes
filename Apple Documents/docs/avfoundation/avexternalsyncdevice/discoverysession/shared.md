---
title: "shared"
path: /documentation/avfoundation/avexternalsyncdevice/discoverysession/shared
url: https://developer.apple.com/documentation/avfoundation/avexternalsyncdevice/discoverysession/shared
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# shared

*Type Property*

The singleton instance of the external sync source device discovery session.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
class var shared: AVExternalSyncDevice.DiscoverySession? { get }
```

## Discussion

Access the one and only external sync device discovery session on this host device using this method. `sharedSession` returns `nil` if the host device doesn’t support external sync devices.

## See Also

### Accessing the shared instance

- [`isSupported`](issupported.md) — Whether external sync devices are supported by this device.
