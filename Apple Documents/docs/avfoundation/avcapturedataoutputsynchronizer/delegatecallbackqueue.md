---
title: "delegateCallbackQueue"
path: /documentation/avfoundation/avcapturedataoutputsynchronizer/delegatecallbackqueue
url: https://developer.apple.com/documentation/avfoundation/avcapturedataoutputsynchronizer/delegatecallbackqueue
kind: property
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# delegateCallbackQueue

*Instance Property*

A dispatch queue for delivering synchronized capture data.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var delegateCallbackQueue: dispatch_queue_t? { get }
```

## Discussion

This property is read-only. You set the delegate object and the dispatch queue for delegate methods together using the [`setDelegate(_:queue:)`](setdelegate(__queue_)~ff6015.md) method.

## See Also

### Receiving synchronized capture data

- [`setDelegate(_:queue:)`](setdelegate(__queue_)~ff6015.md) — Designates a delegate object to receive synchronized data and a dispatch queue for delivering that data.
- [`delegate`](delegate.md) — A delegate object that receives synchronized capture data.
- [`AVCaptureDataOutputSynchronizerDelegate`](../avcapturedataoutputsynchronizerdelegate.md) — Methods for receiving captured data from multiple capture outputs synchronized to the same timestamp.
