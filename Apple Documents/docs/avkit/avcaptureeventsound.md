---
title: "AVCaptureEventSound"
path: /documentation/avkit/avcaptureeventsound
url: https://developer.apple.com/documentation/avkit/avcaptureeventsound
kind: class
module: AVKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# AVCaptureEventSound

*Class*

A sound object for a capture event.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
class AVCaptureEventSound
```

## Overview

> **Important**
>
> To use AirPods Camera Control, it must be available in your country or region. AirPods Camera Control is not currently available in the European Union.

## Topics

### Creating a sound

- [`init(url:)`](avcaptureeventsound/init(url_)-2a6o4~dda1a3.md) — Creates a sound object for a capture event.

### Accessing default sounds

- [`cameraShutter`](avcaptureeventsound/camerashutter.md) — The default sound for photo capture.
- [`beginVideoRecording`](avcaptureeventsound/beginvideorecording.md) — The default sound for starting a video recording.
- [`endVideoRecording`](avcaptureeventsound/endvideorecording.md) — The default sound for ending a video recording.

### Initializers

- [`init(URL:)`](avcaptureeventsound/init(url_)-3e9o9~a528f2.md)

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

### Capture events

- [`AVCaptureEventInteraction`](avcaptureeventinteraction.md) — An object that registers handlers to respond to capture events from system hardware buttons.
- [`AVCaptureEvent`](avcaptureevent.md) — An object that describes a user interaction with a system hardware button.
