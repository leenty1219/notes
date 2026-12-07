---
title: "AVCaptureDevice.InputSource"
path: /documentation/avfoundation/avcapturedevice/inputsource
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/inputsource
kind: class
module: AVFoundation
platforms: "macOS 10.7+"
---

# AVCaptureDevice.InputSource

*Class*

A distinct input source on a capture device.

**Availability:** macOS 10.7+

```swift
class InputSource
```

## Overview

A capture device may optionally present an array of input sources that represent distinct mutually exclusive inputs to the device. For example, an audio capture device might have ADAT optical and analog input sources; a video capture device might have an HDMI or component input source.

## Topics

### Accessing properties

- [`inputSourceID`](inputsource/inputsourceid.md) — An identifier for an input source.
- [`localizedName`](inputsource/localizedname.md) — A localized, human-readable name for the input source.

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

### Configuring input sources

- [`inputSources`](inputsources.md) — An array of input sources that the device supports.
- [`activeInputSource`](activeinputsource.md) — The currently active input source of the device.
