---
title: "AVCaptureBroadcastVideoOutputDelegate"
path: /documentation/avfoundation/avcapturebroadcastvideooutputdelegate
url: https://developer.apple.com/documentation/avfoundation/avcapturebroadcastvideooutputdelegate
kind: protocol
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+"
---

# AVCaptureBroadcastVideoOutputDelegate

*Protocol*

Protocol for receiving broadcast video output events and data.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+

```swift
protocol AVCaptureBroadcastVideoOutputDelegate : NSObjectProtocol
```

## Overview

Objects conforming to this protocol can be set as delegates to receive notifications about broadcast video output operations, including dropped frames and ancillary data processing.

## Topics

### Responding to dropped frames

- [`broadcastVideoOutput(_:didDropVideoFrameWithPresentationTimeStamp:from:)`](avcapturebroadcastvideooutputdelegate/broadcastvideooutput(__diddropvideoframewithpresentationtimestamp_from_)~d5ae37.md) — Called when a video frame is dropped during broadcast video output processing.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Broadcast video output

- [`AVCaptureBroadcastVideoOutput`](avcapturebroadcastvideooutput.md) — [`AVCaptureBroadcastVideoOutput`](avcapturebroadcastvideooutput.md) is a subclass of [`AVCaptureOutput`](avcaptureoutput.md) that delivers broadcast-quality video and ancillary data through the device’s DisplayPort hardware interface (US...
- [`AVCaptureAncillaryDataEncoder`](avcaptureancillarydataencoder.md)
- [`AVCaptureAncillaryDataUserKey`](avcaptureancillarydatauserkey.md) — Clients may use an AVCaptureAncillaryDataUserKey to inspect the [`currentUserDefinedAncillaryData`](avcaptureancillarydataencoder/currentuserdefinedancillarydata.md).
