---
title: "AVCaptureDepthDataOutputDelegate"
path: /documentation/avfoundation/avcapturedepthdataoutputdelegate
url: https://developer.apple.com/documentation/avfoundation/avcapturedepthdataoutputdelegate
kind: protocol
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# AVCaptureDepthDataOutputDelegate

*Protocol*

Methods for receiving depth data produced by a depth capture output.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
protocol AVCaptureDepthDataOutputDelegate : NSObjectProtocol
```

## Topics

### Receiving depth data

- [`depthDataOutput(_:didOutput:timestamp:connection:)`](avcapturedepthdataoutputdelegate/depthdataoutput(__didoutput_timestamp_connection_)~0d9298.md) — Provides newly captured depth data to the delegate.
- [`depthDataOutput(_:didDrop:timestamp:connection:reason:)`](avcapturedepthdataoutputdelegate/depthdataoutput(__diddrop_timestamp_connection_reason_)~666b7f.md) — Informs the delegate that captured depth data was not processed.
- [`AVCaptureOutput.DataDroppedReason`](avcaptureoutput/datadroppedreason.md) — Constants that define reasons for why the system dropped a frame.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Receiving captured depth data

- [`setDelegate(_:callbackQueue:)`](avcapturedepthdataoutput/setdelegate(__callbackqueue_)~6a3865.md) — Designates a delegate object to receive depth data and a dispatch queue for delivering that data.
- [`delegate`](avcapturedepthdataoutput/delegate.md) — A delegate object that receives depth data.
- [`delegateCallbackQueue`](avcapturedepthdataoutput/delegatecallbackqueue.md) — A dispatch queue for delivering depth data.
