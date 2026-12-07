---
title: "localizedName"
path: /documentation/avkit/avcapturedevicedescriptor/localizedname
url: https://developer.apple.com/documentation/avkit/avcapturedevicedescriptor/localizedname
kind: property
module: AVKit
platforms: "iOS 27.1+, iPadOS 27.1+, Mac Catalyst 27.1+"
---

# localizedName

*Instance Property*

A name for the camera that’s suitable for display in your interface.

**Availability:** iOS 27.1+, iPadOS 27.1+, Mac Catalyst 27.1+

```swift
var localizedName: String { get }
```

## Discussion

This value matches the [`localizedName`](../../avfoundation/avcapturedevice/localizedname.md) of the camera it describes.

## See Also

### Identifying the device

- [`uniqueID`](uniqueid.md) — An identifier that uniquely identifies the device’s camera.
