---
title: "delegate"
path: /documentation/avfoundation/avassetresourceloader/delegate
url: https://developer.apple.com/documentation/avfoundation/avassetresourceloader/delegate
kind: property
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# delegate

*Instance Property*

The delegate object to use when handling resource requests.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
weak var delegate: (any AVAssetResourceLoaderDelegate)? { get }
```

## Discussion

The delegate object is responsible for indicating whether or not it is able to handle a resource request. And for those requests it does handle, the delegate object must initiate the loading of the requested resource.

## See Also

### Accessing the delegate

- [`setDelegate(_:queue:)`](setdelegate(__queue_)~ff6015.md) — Sets the delegate and dispatch queue to use with the resource loader.
- [`AVAssetResourceLoaderDelegate`](../avassetresourceloaderdelegate.md) — Methods you can implement to handle resource-loading requests coming from a URL asset.
- [`delegateQueue`](delegatequeue.md) — The dispatch queue to use when handling resource requests.
