---
title: "delegateCallbackQueue"
path: /documentation/avfoundation/avcapturetimecodegenerator/delegatecallbackqueue
url: https://developer.apple.com/documentation/avfoundation/avcapturetimecodegenerator/delegatecallbackqueue
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# delegateCallbackQueue

*Instance Property*

The dispatch queue on which delegate callbacks are invoked.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
var delegateCallbackQueue: dispatch_queue_t? { get }
```

## Discussion

Provides the queue set in [`setDelegate(_:queue:)`](setdelegate(__queue_)~ff6015.md). If no delegate is assigned, this property is `nil`.

## See Also

### Handling delegate callbacks

- [`delegate`](delegate.md) — The delegate that receives timecode updates from the timecode generator.
