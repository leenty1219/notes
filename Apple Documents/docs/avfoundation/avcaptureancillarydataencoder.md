---
title: "AVCaptureAncillaryDataEncoder"
path: /documentation/avfoundation/avcaptureancillarydataencoder
url: https://developer.apple.com/documentation/avfoundation/avcaptureancillarydataencoder
kind: class
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+"
---

# AVCaptureAncillaryDataEncoder

*Class*

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+

```swift
class AVCaptureAncillaryDataEncoder
```

### Inspecting the user defined data

- [`currentUserDefinedAncillaryData`](avcaptureancillarydataencoder/currentuserdefinedancillarydata.md)

## Topics

### Instance Properties

- [`currentUserDefinedAncillaryData`](avcaptureancillarydataencoder/currentuserdefinedancillarydata.md) — This is a representation of the user defined anacillary data.
- [`isEnabled`](avcaptureancillarydataencoder/isenabled.md) — Indicates whether ancillary data should be encoded and transmitted.
- [`userDefinedAncillaryDataSizeRemaining`](avcaptureancillarydataencoder/userdefinedancillarydatasizeremaining.md) — Allows users to track how much data in bytes can be added to the userDefinedAncillaryData.

### Instance Methods

- [`removeRDD18AncillaryData(forTag:)`](avcaptureancillarydataencoder/removerdd18ancillarydata(fortag_)~c326e4.md) — Allows the user to remove the ancillary data associated with the tag.
- [`setRDD18AncillaryData(_:forTag:)`](avcaptureancillarydataencoder/setrdd18ancillarydata(__fortag_)~4f8491.md) — Allows the user to add their own data to be encoded and transmitted using SMPTE RDD 18 standards.
- [`setRDD18AncillaryDataString(_:forTag:)`](avcaptureancillarydataencoder/setrdd18ancillarydatastring(__fortag_)~c79bbb.md) — Allows the user to add their own string to be encoded as data and transmitted using SMPTE RDD 18 standards.
- [`setUserInstanceUID(_:forUserUDAMVersion:)`](avcaptureancillarydataencoder/setuserinstanceuid(__foruserudamversion_)~e94ebe.md) — Set the UID and Version number for the user data.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Related Documentation

- [`AVCaptureBroadcastVideoOutput`](avcapturebroadcastvideooutput.md) — [`AVCaptureBroadcastVideoOutput`](avcapturebroadcastvideooutput.md) is a subclass of [`AVCaptureOutput`](avcaptureoutput.md) that delivers broadcast-quality video and ancillary data through the device’s DisplayPort hardware interface (US...

### Broadcast video output

- [`AVCaptureBroadcastVideoOutput`](avcapturebroadcastvideooutput.md) — [`AVCaptureBroadcastVideoOutput`](avcapturebroadcastvideooutput.md) is a subclass of [`AVCaptureOutput`](avcaptureoutput.md) that delivers broadcast-quality video and ancillary data through the device’s DisplayPort hardware interface (US...
- [`AVCaptureBroadcastVideoOutputDelegate`](avcapturebroadcastvideooutputdelegate.md) — Protocol for receiving broadcast video output events and data.
- [`AVCaptureAncillaryDataUserKey`](avcaptureancillarydatauserkey.md) — Clients may use an AVCaptureAncillaryDataUserKey to inspect the [`currentUserDefinedAncillaryData`](avcaptureancillarydataencoder/currentuserdefinedancillarydata.md).
