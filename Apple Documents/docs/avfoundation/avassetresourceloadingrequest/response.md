---
title: "response"
path: /documentation/avfoundation/avassetresourceloadingrequest/response
url: https://developer.apple.com/documentation/avfoundation/avassetresourceloadingrequest/response
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# response

*Instance Property*

The URL response for the loading request.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
@NSCopying var response: URLResponse? { get set }
```

## Discussion

The value of this property is an instance of [`URLResponse`](../../foundation/urlresponse.md), indicating a response to the loading request. If no response is needed, the value of this property is `nil`.

## See Also

### Reporting the result of the request

- [`finishLoading()`](finishloading().md) — Causes the receiver to treat the processing of the request as complete.
- [`isCancelled`](iscancelled.md) — A Boolean value that indicates whether the request has been cancelled.
- [`finishLoading(with:)`](finishloading(with_)~9766a1.md) — Causes the receiver to handle the failure to load a resource for which a resource loader’s delegate took responsibility.
- [`isFinished`](isfinished.md) — A Boolean value that indicates whether loading of the resource has finished.
- [`finishLoading(with:data:redirect:)`](finishloading(with_data_redirect_)~929036.md) — Causes the receiver to finish loading a resource for which a resource loader’s delegate took responsibility . *(deprecated)*
