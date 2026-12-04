---
title: "AVCaptureDataOutputSynchronizerDelegate"
path: /documentation/avfoundation/avcapturedataoutputsynchronizerdelegate
url: https://developer.apple.com/documentation/avfoundation/avcapturedataoutputsynchronizerdelegate
kind: protocol
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# AVCaptureDataOutputSynchronizerDelegate

*Protocol*

Methods for receiving captured data from multiple capture outputs synchronized to the same timestamp.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
protocol AVCaptureDataOutputSynchronizerDelegate : NSObjectProtocol
```

## Topics

### Receiving synchronized capture data

- [`dataOutputSynchronizer(_:didOutput:)`](avcapturedataoutputsynchronizerdelegate/dataoutputsynchronizer(__didoutput_)~db85a1.md) — Provides a collection of synchronized capture data to the delegate.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Receiving synchronized capture data

- [`setDelegate(_:queue:)`](avcapturedataoutputsynchronizer/setdelegate(__queue_)~ff6015.md) — Designates a delegate object to receive synchronized data and a dispatch queue for delivering that data.
- [`delegate`](avcapturedataoutputsynchronizer/delegate.md) — A delegate object that receives synchronized capture data.
- [`delegateCallbackQueue`](avcapturedataoutputsynchronizer/delegatecallbackqueue.md) — A dispatch queue for delivering synchronized capture data.
