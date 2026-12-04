---
title: "uniqueID"
path: /documentation/avkit/avcapturedevicedescriptor/uniqueid
url: https://developer.apple.com/documentation/avkit/avcapturedevicedescriptor/uniqueid
kind: property
module: AVKit
platforms: "iOS 27.1+, iPadOS 27.1+, Mac Catalyst 27.1+"
---

# uniqueID

*Instance Property*

An identifier that uniquely identifies the device’s camera.

**Availability:** iOS 27.1+, iPadOS 27.1+, Mac Catalyst 27.1+

```swift
var uniqueID: String { get }
```

## Discussion

This value matches the [`uniqueID`](../../avfoundation/avcapturedevice/uniqueid.md) of the camera it describes. Pass it to [`init(uniqueID:)`](../../avfoundation/avcapturedevice/init(uniqueid_)~1bb9f7.md) on a background actor to get the camera itself.

## See Also

### Identifying the device

- [`localizedName`](localizedname.md) — A name for the camera that’s suitable for display in your interface.
