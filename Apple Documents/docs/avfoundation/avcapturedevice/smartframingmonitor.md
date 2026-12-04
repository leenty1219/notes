---
title: "smartFramingMonitor"
path: /documentation/avfoundation/avcapturedevice/smartframingmonitor
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/smartframingmonitor
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# smartFramingMonitor

*Instance Property*

A monitor owned by the device that recommends an optimal framing based on the content in the scene.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
var smartFramingMonitor: AVCaptureSmartFramingMonitor? { get }
```

## Discussion

An ultra wide camera device that supports dynamic aspect ratio configuration may also support “smart framing monitoring”. If this property returns non `nil`, you may use it to listen for framing recommendations by configuring its [`enabledFramings`](../avcapturesmartframingmonitor/enabledframings.md) and calling [`startMonitoring()`](../avcapturesmartframingmonitor/startmonitoring().md). The smart framing monitor only makes recommendations when the current [`activeFormat`](activeformat.md) supports smart framing (see [`isSmartFramingSupported`](format/issmartframingsupported.md)).

## See Also

### Configuring smart framing

- [`AVCaptureSmartFramingMonitor`](../avcapturesmartframingmonitor.md) — An object associated with a capture device that monitors the scene and suggests an optimal framing.
- [`AVCaptureFraming`](../avcaptureframing.md) — A framing, consisting of an aspect ratio and a zoom factor.
