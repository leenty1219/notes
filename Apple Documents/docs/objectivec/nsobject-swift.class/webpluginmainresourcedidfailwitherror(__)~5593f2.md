---
title: "webPlugInMainResourceDidFailWithError(_:)"
path: /documentation/objectivec/nsobject-swift.class/webpluginmainresourcedidfailwitherror(_:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/webpluginmainresourcedidfailwitherror(_:)
kind: method
module: Objective-C Runtime
platforms: "macOS 10.6+"
---

# webPlugInMainResourceDidFailWithError(_:)

*Instance Method*

Invoked when an error occurs loading the main resource.

**Availability:** macOS 10.6+

```swift
func webPlugInMainResourceDidFailWithError(_ error: (any Error)!)
```

## Parameters

- `error`: An error object containing details of why the connection failed to load the request successfully.

## Discussion

This message is invoked when the underlying `NSURLConnection` object for the main resource sends the connection:didFailWithError: message to its delegate.

## See Also

### Main resource messages

- [`webPlugInMainResourceDidFinishLoading()`](webpluginmainresourcedidfinishloading().md) — Invoked when the connection successfully finishes loading data.
- [`webPlugInMainResourceDidReceive(_:)`](webpluginmainresourcedidreceive(__)-5b6f6~fb663f.md) — Invoked when the connection loads data incrementally.
- [`webPlugInMainResourceDidReceive(_:)`](webpluginmainresourcedidreceive(__)-6x7b9~3df967.md) — Invoked when the connection receives sufficient data to construct the URL response for its request.
