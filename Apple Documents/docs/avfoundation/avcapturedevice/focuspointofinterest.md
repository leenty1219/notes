---
title: "focusPointOfInterest"
path: /documentation/avfoundation/avcapturedevice/focuspointofinterest
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/focuspointofinterest
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# focusPointOfInterest

*Instance Property*

The point of interest for focusing.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
var focusPointOfInterest: CGPoint { get set }
```

## Discussion

Setting a value for this property doesn’t initiate a focusing operation. To focus the camera on a point of interest, first set this property’s value, then set the [`focusMode`](focusmode-swift.property.md) property to [`AVCaptureDevice.FocusMode.autoFocus`](focusmode-swift.enum/autofocus.md) or [`AVCaptureDevice.FocusMode.continuousAutoFocus`](focusmode-swift.enum/continuousautofocus.md).

This property’s [`CGPoint`](../../corefoundation/cgpoint.md) value uses a coordinate system where `{0,0}` is the top-left of the picture area and `{1,1}` is the bottom-right. This coordinate system is always relative to a landscape device orientation with the home button on the right, regardless of the actual device orientation. You can convert between this coordinate system and view coordinates using [`AVCaptureVideoPreviewLayer`](../avcapturevideopreviewlayer.md) methods.

Before changing the value of this property, you must call [`lockForConfiguration()`](lockforconfiguration().md) to acquire exclusive access to the device’s configuration properties. Otherwise, setting the value of this property raises an exception. When you finish configuring the device, call [`unlockForConfiguration()`](unlockforconfiguration().md) to release the lock and allow other devices to configure the settings.

This property is key-value observable.

## See Also

### Setting a focus point of interest

- [`isFocusPointOfInterestSupported`](isfocuspointofinterestsupported.md) — A Boolean value that indicates whether the device supports a point of interest for focus.
