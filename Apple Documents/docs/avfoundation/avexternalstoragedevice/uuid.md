---
title: "uuid"
path: /documentation/avfoundation/avexternalstoragedevice/uuid
url: https://developer.apple.com/documentation/avfoundation/avexternalstoragedevice/uuid
kind: property
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+"
---

# uuid

*Instance Property*

The external storage device’s unique identifier.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+

```swift
var uuid: UUID? { get }
```

## Discussion

The value is `nil` when the system can’t retrieve information from external storage device.

## See Also

### Inspecting a storage device

- [`isConnected`](isconnected.md) — A Boolean value that indicates whether the system has a connection to the external storage device.
- [`displayName`](displayname.md) — The name of an external storage device that’s appropriate for a user interface.
- [`freeSize`](freesize.md) — The amount of free storage space, in bytes, that’s available on the external storage device.
- [`totalSize`](totalsize.md) — The total amount of storage space, in bytes, that’s available on the external storage device.
- [`isNotRecommendedForCaptureUse`](isnotrecommendedforcaptureuse.md) — A Boolean value that indicates whether the external storage device is suitable for camera capture. *(deprecated)*
- [`reasonsNotRecommendedForCaptureUse`](reasonsnotrecommendedforcaptureuse.md)
- [`AVExternalStorageDevice.ReasonNotRecommendedForCaptureUse`](reasonnotrecommendedforcaptureuse.md)
