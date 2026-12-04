---
title: "focusTrackedObject"
path: /documentation/avfoundation/avmetadataobject/objecttype/focustrackedobject
url: https://developer.apple.com/documentation/avfoundation/avmetadataobject/objecttype/focustrackedobject
kind: property
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+"
---

# focusTrackedObject

*Type Property*

An identifier for an instance of [`AVMetadataFocusTrackedObject`](../../avmetadatafocustrackedobject.md).

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+

```swift
static let focusTrackedObject: AVMetadataObject.ObjectType
```

## Discussion

This metadata object type is only available when the source [`AVCaptureDevice`](../../avcapturedevice.md)’s `activeFormat` has `AVCaptureDeviceFormat/isContinuousAutoFocusTrackingSupported` equal to `true`. It can therefore appear and disappear from [`availableMetadataObjectTypes`](../../avcapturemetadataoutput/availablemetadataobjecttypes.md) as the active format changes; observers should not assume it is statically available for the lifetime of the session.
