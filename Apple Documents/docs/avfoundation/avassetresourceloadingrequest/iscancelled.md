---
title: "isCancelled"
path: /documentation/avfoundation/avassetresourceloadingrequest/iscancelled
url: https://developer.apple.com/documentation/avfoundation/avassetresourceloadingrequest/iscancelled
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# isCancelled

*Instance Property*

A Boolean value that indicates whether the request has been cancelled.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
var isCancelled: Bool { get }
```

## Discussion

[`true`](../../swift/true.md) when the resource loader cancels the loading of a request, just prior to sending the message [`resourceLoader(_:didCancel:)`](../avassetresourceloaderdelegate/resourceloader(__didcancel_)-3nl51~fc5a35.md) to the delegate.

## See Also

### Reporting the result of the request

- [`response`](response.md) — The URL response for the loading request.
- [`finishLoading()`](finishloading().md) — Causes the receiver to treat the processing of the request as complete.
- [`finishLoading(with:)`](finishloading(with_)~9766a1.md) — Causes the receiver to handle the failure to load a resource for which a resource loader’s delegate took responsibility.
- [`isFinished`](isfinished.md) — A Boolean value that indicates whether loading of the resource has finished.
- [`finishLoading(with:data:redirect:)`](finishloading(with_data_redirect_)~929036.md) — Causes the receiver to finish loading a resource for which a resource loader’s delegate took responsibility . *(deprecated)*
