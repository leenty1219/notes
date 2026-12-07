---
title: "delegateCallbackQueue"
path: /documentation/avfoundation/avcapturebroadcastvideooutput/delegatecallbackqueue
url: https://developer.apple.com/documentation/avfoundation/avcapturebroadcastvideooutput/delegatecallbackqueue
kind: property
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+"
---

# delegateCallbackQueue

*Instance Property*

The dispatch queue on which all [`AVCaptureBroadcastVideoOutputDelegate`](../avcapturebroadcastvideooutputdelegate.md) methods will be called.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+

```swift
var delegateCallbackQueue: dispatch_queue_t? { get }
```

## Discussion

The value of this property is a dispatch queue on which all delegate method calls will be serialized. If you have not called the [`setDelegate(_:queue:)`](setdelegate(__queue_)~ff6015.md) method, the value of this property will be `nil`.

## See Also

### Related Documentation

- [`delegate`](delegate.md) — The receiver’s delegate.
- [`setDelegate(_:queue:)`](setdelegate(__queue_)~ff6015.md) — Sets the receiver’s delegate and the dispatch queue on which the delegate will be called.

### Managing the Output

- [`delegate`](delegate.md) — The receiver’s delegate.
- [`setDelegate(_:queue:)`](setdelegate(__queue_)~ff6015.md) — Sets the receiver’s delegate and the dispatch queue on which the delegate will be called.
