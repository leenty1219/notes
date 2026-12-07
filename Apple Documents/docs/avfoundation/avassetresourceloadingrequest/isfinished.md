---
title: "isFinished"
path: /documentation/avfoundation/avassetresourceloadingrequest/isfinished
url: https://developer.apple.com/documentation/avfoundation/avassetresourceloadingrequest/isfinished
kind: property
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# isFinished

*Instance Property*

A Boolean value that indicates whether loading of the resource has finished.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
var isFinished: Bool { get }
```

## Discussion

The value of this property is [`false`](../../swift/false.md) initially. The value changes to [`true`](../../swift/true.md) when the delegate object handling the request calls the [`finishLoading(with:data:redirect:)`](finishloading(with_data_redirect_)~929036.md) or [`finishLoading(with:)`](finishloading(with_)~9766a1.md) method.

## See Also

### Reporting the result of the request

- [`response`](response.md) — The URL response for the loading request.
- [`finishLoading()`](finishloading().md) — Causes the receiver to treat the processing of the request as complete.
- [`isCancelled`](iscancelled.md) — A Boolean value that indicates whether the request has been cancelled.
- [`finishLoading(with:)`](finishloading(with_)~9766a1.md) — Causes the receiver to handle the failure to load a resource for which a resource loader’s delegate took responsibility.
- [`finishLoading(with:data:redirect:)`](finishloading(with_data_redirect_)~929036.md) — Causes the receiver to finish loading a resource for which a resource loader’s delegate took responsibility . *(deprecated)*
