---
title: "AVCaptureAudioPreviewOutput"
path: /documentation/avfoundation/avcaptureaudiopreviewoutput
url: https://developer.apple.com/documentation/avfoundation/avcaptureaudiopreviewoutput
kind: class
module: AVFoundation
platforms: "macOS 10.7+"
---

# AVCaptureAudioPreviewOutput

*Class*

A capture output that provides a preview of the captured audio.

**Availability:** macOS 10.7+

```swift
class AVCaptureAudioPreviewOutput
```

## Topics

### Creating preview output

- [`init()`](avcaptureaudiopreviewoutput/init().md) — Creates an audio preview output object.

### Configuring the output

- [`volume`](avcaptureaudiopreviewoutput/volume.md) — The output volume of the audio preview.
- [`outputDeviceUniqueID`](avcaptureaudiopreviewoutput/outputdeviceuniqueid.md) — The unique identifier of the Core Audio output device to use for audio preview.

## Relationships

### Inherits From

- [`AVCaptureOutput`](avcaptureoutput.md) — An abstract superclass for objects that provide media output destinations for a capture session.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Capture preview

- [`AVCaptureVideoPreviewLayer`](avcapturevideopreviewlayer.md) — A Core Animation layer that displays video from a camera device.
