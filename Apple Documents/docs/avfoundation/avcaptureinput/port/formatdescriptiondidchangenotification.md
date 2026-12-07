---
title: "formatDescriptionDidChangeNotification"
path: /documentation/avfoundation/avcaptureinput/port/formatdescriptiondidchangenotification
url: https://developer.apple.com/documentation/avfoundation/avcaptureinput/port/formatdescriptiondidchangenotification
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# formatDescriptionDidChangeNotification

*Type Property*

A notification the system posts when the capture input port’s format description changes.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
class let formatDescriptionDidChangeNotification: NSNotification.Name
```

## Discussion

The notification’s [`object`](../../../foundation/notification/object.md) property contains the [`AVCaptureInput.Port`](../port.md) object whose format changed.
