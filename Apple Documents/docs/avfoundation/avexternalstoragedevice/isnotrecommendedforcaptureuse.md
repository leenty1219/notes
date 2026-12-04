---
title: "isNotRecommendedForCaptureUse"
path: /documentation/avfoundation/avexternalstoragedevice/isnotrecommendedforcaptureuse
url: https://developer.apple.com/documentation/avfoundation/avexternalstoragedevice/isnotrecommendedforcaptureuse
kind: property
module: AVFoundation
platforms: "iOS 17.0+ (deprecated 27.0), iPadOS 17.0+ (deprecated 27.0), Mac Catalyst 17.0+ (deprecated 27.0), macOS 14.0+ (deprecated 27.0), tvOS 17.0+ (deprecated 27.0)"
---

# isNotRecommendedForCaptureUse

*Instance Property*

A Boolean value that indicates whether the external storage device is suitable for camera capture.

**Availability:** iOS 17.0+ (deprecated 27.0), iPadOS 17.0+ (deprecated 27.0), Mac Catalyst 17.0+ (deprecated 27.0), macOS 14.0+ (deprecated 27.0), tvOS 17.0+ (deprecated 27.0)

```swift
var isNotRecommendedForCaptureUse: Bool { get }
```

## See Also

### Inspecting a storage device

- [`isConnected`](isconnected.md) — A Boolean value that indicates whether the system has a connection to the external storage device.
- [`displayName`](displayname.md) — The name of an external storage device that’s appropriate for a user interface.
- [`uuid`](uuid.md) — The external storage device’s unique identifier.
- [`freeSize`](freesize.md) — The amount of free storage space, in bytes, that’s available on the external storage device.
- [`totalSize`](totalsize.md) — The total amount of storage space, in bytes, that’s available on the external storage device.
- [`reasonsNotRecommendedForCaptureUse`](reasonsnotrecommendedforcaptureuse.md)
- [`AVExternalStorageDevice.ReasonNotRecommendedForCaptureUse`](reasonnotrecommendedforcaptureuse.md)
