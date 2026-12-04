---
title: "AVExternalStorageDevice.ReasonNotRecommendedForCaptureUse"
path: /documentation/avfoundation/avexternalstoragedevice/reasonnotrecommendedforcaptureuse
url: https://developer.apple.com/documentation/avfoundation/avexternalstoragedevice/reasonnotrecommendedforcaptureuse
kind: struct
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+"
---

# AVExternalStorageDevice.ReasonNotRecommendedForCaptureUse

*Structure*

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+

```swift
struct ReasonNotRecommendedForCaptureUse
```

## Overview

Constants indicating the reasons external storage device is not recommended for capturing high data rate videos based on https://support.apple.com/en-us/109041.

## Topics

### Creating a reason

- [`init(rawValue:)`](reasonnotrecommendedforcaptureuse/init(rawvalue_)~856649.md)

### Reasons

- [`encrypted`](reasonnotrecommendedforcaptureuse/encrypted.md)
- [`slowWritingSpeed`](reasonnotrecommendedforcaptureuse/slowwritingspeed.md)
- [`unknownWritingSpeed`](reasonnotrecommendedforcaptureuse/unknownwritingspeed.md)
- [`unsupportedFileSystem`](reasonnotrecommendedforcaptureuse/unsupportedfilesystem.md)

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Inspecting a storage device

- [`isConnected`](isconnected.md) — A Boolean value that indicates whether the system has a connection to the external storage device.
- [`displayName`](displayname.md) — The name of an external storage device that’s appropriate for a user interface.
- [`uuid`](uuid.md) — The external storage device’s unique identifier.
- [`freeSize`](freesize.md) — The amount of free storage space, in bytes, that’s available on the external storage device.
- [`totalSize`](totalsize.md) — The total amount of storage space, in bytes, that’s available on the external storage device.
- [`isNotRecommendedForCaptureUse`](isnotrecommendedforcaptureuse.md) — A Boolean value that indicates whether the external storage device is suitable for camera capture. *(deprecated)*
- [`reasonsNotRecommendedForCaptureUse`](reasonsnotrecommendedforcaptureuse.md)
