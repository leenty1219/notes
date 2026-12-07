---
title: "AVCaptureExternalDisplayConfiguration"
path: /documentation/avfoundation/avcaptureexternaldisplayconfiguration
url: https://developer.apple.com/documentation/avfoundation/avcaptureexternaldisplayconfiguration
kind: class
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# AVCaptureExternalDisplayConfiguration

*Class*

A class you use to specify a configuration to your external display configurator.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
class AVCaptureExternalDisplayConfiguration
```

## Overview

Using an [`AVCaptureExternalDisplayConfiguration`](avcaptureexternaldisplayconfiguration.md), you direct your [`AVCaptureExternalDisplayConfigurator`](avcaptureexternaldisplayconfigurator.md) how to configure an external display to match your device’s active video format.

## Topics

### Modifying the configuration

- [`bypassColorSpaceConversion`](avcaptureexternaldisplayconfiguration/bypasscolorspaceconversion.md) — A property indicating whether the color space of the configurator’s preview layer should be preserved on the output display by avoiding color space conversions.
- [`preferredResolution`](avcaptureexternaldisplayconfiguration/preferredresolution.md) — Your preferred external display resolution.
- [`shouldMatchFrameRate`](avcaptureexternaldisplayconfiguration/shouldmatchframerate.md) — A property indicating whether the frame rate of the external display should be configured to match the camera’s frame rate.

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

### External display output

- [`AVCaptureExternalDisplayConfigurator`](avcaptureexternaldisplayconfigurator.md) — A configurator class allowing you to configure properties of an external display to match the camera’s active video format.
