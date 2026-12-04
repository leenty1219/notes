---
title: "AVFrameRateRange"
path: /documentation/avfoundation/avframeraterange
url: https://developer.apple.com/documentation/avfoundation/avframeraterange
kind: class
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+"
---

# AVFrameRateRange

*Class*

An immutable type that represents a range of valid frame rates.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+

```swift
class AVFrameRateRange
```

## Overview

An AVFrameRateRange object is immutable.

An [`AVCaptureDevice.Format`](avcapturedevice/format.md) object wraps a CMFormatDescription and expresses a range of valid video frame rates as an array of `AVFrameRateRange` objects.

An [`AVCaptureDevice`](avcapturedevice.md) object uses `AVCaptureDeviceFormat` to describe the formats it supports and the currently-active format.

## Topics

### Accessing properties

- [`maxFrameDuration`](avframeraterange/maxframeduration.md) — The maximum frame duration supported by the range.
- [`maxFrameRate`](avframeraterange/maxframerate.md) — The maximum frame rate supported by the range.
- [`minFrameDuration`](avframeraterange/minframeduration.md) — The minimum frame duration supported by the range.
- [`minFrameRate`](avframeraterange/minframerate.md) — The minimum frame rate supported by the range.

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

### Determining video capture support

- [`isAutoVideoFrameRateSupported`](avcapturedevice/format/isautovideoframeratesupported.md) — A Boolean value that Indicates whether the format supports performing automatic video frame rate adjustments.
- [`videoSupportedFrameRateRanges`](avcapturedevice/format/videosupportedframerateranges.md) — A list of frame rate ranges that a format supports.
- [`isVideoBinned`](avcapturedevice/format/isvideobinned.md) — A Boolean value that indicates whether the format produces video data in a binned format.
- [`isVideoHDRSupported`](avcapturedevice/format/isvideohdrsupported.md) — A Boolean value that indicates whether the format supports high dynamic range streaming.
- [`isMultiCamSupported`](avcapturedevice/format/ismulticamsupported.md) — A Boolean value that indicates whether a multi-camera capture session supports this format.
