---
title: "delegateCallbackQueue"
path: /documentation/avfoundation/avcapturedepthdataoutput/delegatecallbackqueue
url: https://developer.apple.com/documentation/avfoundation/avcapturedepthdataoutput/delegatecallbackqueue
kind: property
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# delegateCallbackQueue

*Instance Property*

A dispatch queue for delivering depth data.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var delegateCallbackQueue: dispatch_queue_t? { get }
```

## Discussion

This property is read-only. You set the delegate object and the dispatch queue for calling delegate methods together using the [`setDelegate(_:callbackQueue:)`](setdelegate(__callbackqueue_)~6a3865.md) method.

## See Also

### Receiving captured depth data

- [`setDelegate(_:callbackQueue:)`](setdelegate(__callbackqueue_)~6a3865.md) — Designates a delegate object to receive depth data and a dispatch queue for delivering that data.
- [`delegate`](delegate.md) — A delegate object that receives depth data.
- [`AVCaptureDepthDataOutputDelegate`](../avcapturedepthdataoutputdelegate.md) — Methods for receiving depth data produced by a depth capture output.
