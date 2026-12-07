---
title: "webPlugInMainResourceDidReceive(_:)"
path: /documentation/objectivec/nsobject-swift.class/webpluginmainresourcedidreceive(_:)-5b6f6
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/webpluginmainresourcedidreceive(_:)-5b6f6
kind: method
module: Objective-C Runtime
platforms: "macOS 10.6+"
---

# webPlugInMainResourceDidReceive(_:)

*Instance Method*

Invoked when the connection loads data incrementally.

**Availability:** macOS 10.6+

```swift
func webPlugInMainResourceDidReceive(_ data: Data!)
```

## Parameters

- `data`: The newly available data.

## Discussion

This message is invoked when the `WebPlugInShouldLoadMainResourceKey` plug-in command-line argument is set to [`NO`](../no.md) and the underlying `NSURLConnection` object for the main resource sends the connection:didReceiveData: message to its delegate.

## See Also

### Main resource messages

- [`webPlugInMainResourceDidFailWithError(_:)`](webpluginmainresourcedidfailwitherror(__)~5593f2.md) — Invoked when an error occurs loading the main resource.
- [`webPlugInMainResourceDidFinishLoading()`](webpluginmainresourcedidfinishloading().md) — Invoked when the connection successfully finishes loading data.
- [`webPlugInMainResourceDidReceive(_:)`](webpluginmainresourcedidreceive(__)-6x7b9~3df967.md) — Invoked when the connection receives sufficient data to construct the URL response for its request.
