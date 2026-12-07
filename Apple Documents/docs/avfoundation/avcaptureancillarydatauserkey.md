---
title: "AVCaptureAncillaryDataUserKey"
path: /documentation/avfoundation/avcaptureancillarydatauserkey
url: https://developer.apple.com/documentation/avfoundation/avcaptureancillarydatauserkey
kind: struct
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+"
---

# AVCaptureAncillaryDataUserKey

*Structure*

Clients may use an AVCaptureAncillaryDataUserKey to inspect the [`currentUserDefinedAncillaryData`](avcaptureancillarydataencoder/currentuserdefinedancillarydata.md).

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+

```swift
struct AVCaptureAncillaryDataUserKey
```

## Topics

### Creating a user key

- [`init(rawValue:)`](avcaptureancillarydatauserkey/init(rawvalue_)~856649.md)

### Type Properties

- [`rdd18InstanceUID`](avcaptureancillarydatauserkey/rdd18instanceuid.md) — An AVCaptureAncillaryDataEncoder key corresponding with the optional RDD18 user defined metadata Instance UID
- [`rdd18UDAMSetVersion`](avcaptureancillarydatauserkey/rdd18udamsetversion.md) — An AVCaptureAncillaryDataEncoder key corresponding with the optional RDD18 user defined metadata UDAM Set Version
- [`rdd18UserItems`](avcaptureancillarydatauserkey/rdd18useritems.md) — An AVCaptureAncillaryDataEncoder key corresponding with RDD18 user defined metadata

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Broadcast video output

- [`AVCaptureBroadcastVideoOutput`](avcapturebroadcastvideooutput.md) — [`AVCaptureBroadcastVideoOutput`](avcapturebroadcastvideooutput.md) is a subclass of [`AVCaptureOutput`](avcaptureoutput.md) that delivers broadcast-quality video and ancillary data through the device’s DisplayPort hardware interface (US...
- [`AVCaptureBroadcastVideoOutputDelegate`](avcapturebroadcastvideooutputdelegate.md) — Protocol for receiving broadcast video output events and data.
- [`AVCaptureAncillaryDataEncoder`](avcaptureancillarydataencoder.md)
