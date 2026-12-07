---
title: "AVCaptureExternalDisplayConfigurator"
path: /documentation/avfoundation/avcaptureexternaldisplayconfigurator
url: https://developer.apple.com/documentation/avfoundation/avcaptureexternaldisplayconfigurator
kind: class
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# AVCaptureExternalDisplayConfigurator

*Class*

A configurator class allowing you to configure properties of an external display to match the camera’s active video format.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
class AVCaptureExternalDisplayConfigurator
```

## Overview

An [`AVCaptureExternalDisplayConfigurator`](avcaptureexternaldisplayconfigurator.md) allows you to configure a connected external display to output a clean feed using a `CALayer`. Using the configurator, you can opt into automatic adjustment of the external display’s color space and / or frame rate to match your device’s capture configuration. These adjustments are only applied to the external display, not to the device.

> **Note**
>
> Not all displays support the same configuration options as the device’s capture formats. Your adjustments to the external display are applied with utmost effort to accurately represent the capture device. When your capture device’s [`activeFormat`](avcapturedevice/activeformat.md) is unavailable on the external display, the configurator automatically chooses the closest available format.

## Topics

### Determining configuration support

- [`isMatchingFrameRateSupported`](avcaptureexternaldisplayconfigurator/ismatchingframeratesupported.md) — Whether the external display supports matching frame rate to a capture device.
- [`isPreferredResolutionSupported`](avcaptureexternaldisplayconfigurator/ispreferredresolutionsupported.md) — Whether the external display supports configuration to your preferred resolution.
- [`isBypassingColorSpaceConversionSupported`](avcaptureexternaldisplayconfigurator/isbypassingcolorspaceconversionsupported.md) — Whether the external display supports bypassing color space conversion.

### Creating an external display configurator

- [`init(device:previewLayer:configuration:)`](avcaptureexternaldisplayconfigurator/init(device_previewlayer_configuration_)~ff63ae.md) — An external display configurator instance that attempts to synchronize the preview layer configuration with the device capture configuration.

### Inspecting the configurator

- [`activeExternalDisplayFrameRate`](avcaptureexternaldisplayconfigurator/activeexternaldisplayframerate.md) — The currently configured frame rate on the external display that’s displaying the preview layer.
- [`device`](avcaptureexternaldisplayconfigurator/device.md) — The device for which the coordinator configures the preview layer.
- [`isActive`](avcaptureexternaldisplayconfigurator/isactive.md) — This property tells you whether the configurator is actively configuring the external display.
- [`previewLayer`](avcaptureexternaldisplayconfigurator/previewlayer.md) — The layer for which the configurator adjusts display properties to match the device’s state.

### Stopping configuration

- [`stop()`](avcaptureexternaldisplayconfigurator/stop().md) — Forces the external display configurator to asynchronously stop configuring the external display.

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

- [`AVCaptureExternalDisplayConfiguration`](avcaptureexternaldisplayconfiguration.md) — A class you use to specify a configuration to your external display configurator.
