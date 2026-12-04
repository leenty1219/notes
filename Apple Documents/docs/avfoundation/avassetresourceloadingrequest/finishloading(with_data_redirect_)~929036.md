---
title: "finishLoading(with:data:redirect:)"
path: /documentation/avfoundation/avassetresourceloadingrequest/finishloading(with:data:redirect:)
url: https://developer.apple.com/documentation/avfoundation/avassetresourceloadingrequest/finishloading(with:data:redirect:)
kind: method
module: AVFoundation
platforms: "macOS 10.15+ (deprecated 10.15), tvOS 9.0+ (deprecated 9.0)"
---

# finishLoading(with:data:redirect:)

*Instance Method*

Causes the receiver to finish loading a resource for which a resource loader’s delegate took responsibility .

**Availability:** macOS 10.15+ (deprecated 10.15), tvOS 9.0+ (deprecated 9.0)

```swift
func finishLoading(with response: URLResponse?, data: Data?, redirect: URLRequest?)
```

## Parameters

- `response`: The response object for the requested resource. Use the request object in the receiver’s [`request`](request.md) property to get information about the requested resource.
- `data`: The data of the resource. If no data is available, specify `nil`.
- `redirect`: When redirecting a resource request, use this parameter to specify the corresponding [`NSURLRequest`](../../foundation/nsurlrequest.md) object. If you are handling the request and not redirecting it, specify `nil`.

## Discussion

When a resource loader’s delegate takes responsibility for loading a resource, it calls this method to indicate that the resource was loaded successfully. This method marks the loading request as finished and returns the provided data back to the resource loader object for processing.

## See Also

### Reporting the result of the request

- [`response`](response.md) — The URL response for the loading request.
- [`finishLoading()`](finishloading().md) — Causes the receiver to treat the processing of the request as complete.
- [`isCancelled`](iscancelled.md) — A Boolean value that indicates whether the request has been cancelled.
- [`finishLoading(with:)`](finishloading(with_)~9766a1.md) — Causes the receiver to handle the failure to load a resource for which a resource loader’s delegate took responsibility.
- [`isFinished`](isfinished.md) — A Boolean value that indicates whether loading of the resource has finished.
