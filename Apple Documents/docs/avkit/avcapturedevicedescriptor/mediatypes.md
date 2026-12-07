---
title: "mediaTypes"
path: /documentation/avkit/avcapturedevicedescriptor/mediatypes
url: https://developer.apple.com/documentation/avkit/avcapturedevicedescriptor/mediatypes
kind: property
module: AVKit
platforms: "iOS 27.1+, iPadOS 27.1+, Mac Catalyst 27.1+"
---

# mediaTypes

*Instance Property*

The kinds of media the camera captures.

**Availability:** iOS 27.1+, iPadOS 27.1+, Mac Catalyst 27.1+

```swift
var mediaTypes: Set<AVMediaType> { get }
```

## Discussion

The set of [`AVMediaType`](../../avfoundation/avmediatype.md) values the camera supports, such as video or audio.

## See Also

### Inspecting the device’s characteristics

- [`deviceType`](devicetype.md) — The kind of camera, such as a wide-angle or telephoto camera.
- [`position`](position.md) — The physical position of the camera on the device.
