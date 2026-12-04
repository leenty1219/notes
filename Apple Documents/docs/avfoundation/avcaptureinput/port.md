---
title: "AVCaptureInput.Port"
path: /documentation/avfoundation/avcaptureinput/port
url: https://developer.apple.com/documentation/avfoundation/avcaptureinput/port
kind: class
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# AVCaptureInput.Port

*Class*

An object that represents a stream of data that a capture input provides.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
class Port
```

## Overview

Instances of [`AVCaptureInput`](../avcaptureinput.md) have one or more input ports, one for each data stream they can produce. For example, an [`AVCaptureDeviceInput`](../avcapturedeviceinput.md) object presenting one video data stream has one port.

## Topics

### Inspecting an input port

- [`isEnabled`](port/isenabled.md) — A Boolean value that indicates whether the port is in an enabled state.
- [`mediaType`](port/mediatype.md) — The media type of the port.
- [`formatDescription`](port/formatdescription.md) — A description of the port format.
- [`sourceDeviceType`](port/sourcedevicetype.md) — The device type of the source camera that provides data to the port.
- [`sourceDevicePosition`](port/sourcedeviceposition.md) — The position of the source device providing input through this port.
- [`clock`](port/clock.md) — An object that represents the capture device’s clock.

### Observing format changes

- [`formatDescriptionDidChangeNotification`](port/formatdescriptiondidchangenotification.md) — A notification the system posts when the capture input port’s format description changes.

### Accessing the input

- [`input`](port/input.md) — The input object that owns the port.

## Relationships

### Inherits From

- [`NSObject`](../../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Accessing ports

- [`ports`](ports.md) — The ports available on a capture input.
