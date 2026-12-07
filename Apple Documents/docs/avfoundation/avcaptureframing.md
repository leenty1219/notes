---
title: "AVCaptureFraming"
path: /documentation/avfoundation/avcaptureframing
url: https://developer.apple.com/documentation/avfoundation/avcaptureframing
kind: class
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# AVCaptureFraming

*Class*

A framing, consisting of an aspect ratio and a zoom factor.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
class AVCaptureFraming
```

## Overview

An [`AVCaptureSmartFramingMonitor`](avcapturesmartframingmonitor.md) provides framing recommendations using this object.

## Topics

### Inspecting a framing

- [`aspectRatio`](avcaptureframing/aspectratio.md) — An aspect ratio.
- [`zoomFactor`](avcaptureframing/zoomfactor.md) — A zoom factor.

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

### Configuring smart framing

- [`smartFramingMonitor`](avcapturedevice/smartframingmonitor.md) — A monitor owned by the device that recommends an optimal framing based on the content in the scene.
- [`AVCaptureSmartFramingMonitor`](avcapturesmartframingmonitor.md) — An object associated with a capture device that monitors the scene and suggests an optimal framing.
