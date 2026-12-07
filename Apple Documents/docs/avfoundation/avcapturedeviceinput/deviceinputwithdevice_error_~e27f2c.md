---
title: "deviceInputWithDevice:error:"
path: /documentation/avfoundation/avcapturedeviceinput/deviceinputwithdevice:error:
url: https://developer.apple.com/documentation/avfoundation/avcapturedeviceinput/deviceinputwithdevice:error:
kind: method
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# deviceInputWithDevice:error:

*Type Method*

Returns a new input for the specified capture device.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```occ
+ (instancetype) deviceInputWithDevice:(AVCaptureDevice *) device error:(NSError **) outError;
```

## Parameters

- `device`: The device from which to capture input.
- `outError`: If an error occurs during initialization, upon return contains an `NSError` object describing the problem.

## Return Value

A new capture input.

## See Also

### Creating an input

- [`init(device:)`](init(device_)~3cfc92.md) — Creates an input for the specified capture device.
