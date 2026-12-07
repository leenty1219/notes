---
title: "webPlugInMainResourceDidFinishLoading()"
path: /documentation/objectivec/nsobject-swift.class/webpluginmainresourcedidfinishloading()
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/webpluginmainresourcedidfinishloading()
kind: method
module: Objective-C Runtime
platforms: "macOS 10.6+"
---

# webPlugInMainResourceDidFinishLoading()

*Instance Method*

Invoked when the connection successfully finishes loading data.

**Availability:** macOS 10.6+

```swift
func webPlugInMainResourceDidFinishLoading()
```

## Discussion

This message is invoked when the `WebPlugInShouldLoadMainResourceKey` plug-in command-line argument is set to [`NO`](../no.md) and the underlying `NSURLConnection` object for the main resource sends the connectionDidFinishLoading: message to its delegate.

## See Also

### Main resource messages

- [`webPlugInMainResourceDidFailWithError(_:)`](webpluginmainresourcedidfailwitherror(__)~5593f2.md) — Invoked when an error occurs loading the main resource.
- [`webPlugInMainResourceDidReceive(_:)`](webpluginmainresourcedidreceive(__)-5b6f6~fb663f.md) — Invoked when the connection loads data incrementally.
- [`webPlugInMainResourceDidReceive(_:)`](webpluginmainresourcedidreceive(__)-6x7b9~3df967.md) — Invoked when the connection receives sufficient data to construct the URL response for its request.
