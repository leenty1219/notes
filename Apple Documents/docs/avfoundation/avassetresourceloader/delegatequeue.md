---
title: "delegateQueue"
path: /documentation/avfoundation/avassetresourceloader/delegatequeue
url: https://developer.apple.com/documentation/avfoundation/avassetresourceloader/delegatequeue
kind: property
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# delegateQueue

*Instance Property*

The dispatch queue to use when handling resource requests.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
var delegateQueue: dispatch_queue_t? { get }
```

## Discussion

Resource requests are processed synchronously on the specified dispatch queue.

## See Also

### Accessing the delegate

- [`setDelegate(_:queue:)`](setdelegate(__queue_)~ff6015.md) — Sets the delegate and dispatch queue to use with the resource loader.
- [`delegate`](delegate.md) — The delegate object to use when handling resource requests.
- [`AVAssetResourceLoaderDelegate`](../avassetresourceloaderdelegate.md) — Methods you can implement to handle resource-loading requests coming from a URL asset.
