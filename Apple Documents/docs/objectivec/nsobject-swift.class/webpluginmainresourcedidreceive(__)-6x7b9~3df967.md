---
title: "webPlugInMainResourceDidReceive(_:)"
path: /documentation/objectivec/nsobject-swift.class/webpluginmainresourcedidreceive(_:)-6x7b9
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/webpluginmainresourcedidreceive(_:)-6x7b9
kind: method
module: Objective-C Runtime
platforms: "macOS 10.6+"
---

# webPlugInMainResourceDidReceive(_:)

*Instance Method*

Invoked when the connection receives sufficient data to construct the URL response for its request.

**Availability:** macOS 10.6+

```swift
func webPlugInMainResourceDidReceive(_ response: URLResponse!)
```

## Parameters

- `response`: The URL response for the connection’s request.

## Discussion

This message is invoked when the `WebPlugInShouldLoadMainResourceKey` plug-in command-line argument is set to [`NO`](../no.md) and the underlying `NSURLConnection` object for the main resource sends the connection:didReceiveResponse: message to its delegate.

## See Also

### Main resource messages

- [`webPlugInMainResourceDidFailWithError(_:)`](webpluginmainresourcedidfailwitherror(__)~5593f2.md) — Invoked when an error occurs loading the main resource.
- [`webPlugInMainResourceDidFinishLoading()`](webpluginmainresourcedidfinishloading().md) — Invoked when the connection successfully finishes loading data.
- [`webPlugInMainResourceDidReceive(_:)`](webpluginmainresourcedidreceive(__)-5b6f6~fb663f.md) — Invoked when the connection loads data incrementally.
