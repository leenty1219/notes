---
title: "setDestination(_:allowOverwrite:)"
path: /documentation/foundation/nsurldownload/setdestination(_:allowoverwrite:)
url: https://developer.apple.com/documentation/foundation/nsurldownload/setdestination(_:allowoverwrite:)
kind: method
module: Foundation
platforms: "macOS 10.2+"
---

# setDestination(_:allowOverwrite:)

*Instance Method*

Sets the destination path of the downloaded file.

**Availability:** macOS 10.2+

```swift
func setDestination(_ path: String, allowOverwrite: Bool)
```

## Parameters

- `path`: The path for the downloaded file.
- `allowOverwrite`: [`true`](../../swift/true.md) if an existing file at `path` can be replaced, [`false`](../../swift/false.md) otherwise.

## Discussion

If `allowOverwrite` is [`false`](../../swift/false.md) and a file already exists at `path`, a unique filename will be created for the downloaded file by appending a number to the filename. The delegate can implement the [`download(_:didCreateDestination:)`](../nsurldownloaddelegate/download(__didcreatedestination_)~cc7e00.md) delegate method to determine the filename used when the file is written to disk.

### Special Considerations

An `NSURLDownload` instance ignores multiple calls to this method.

## See Also

### Related Documentation

- [`download(_:decideDestinationWithSuggestedFilename:)`](../nsurldownloaddelegate/download(__decidedestinationwithsuggestedfilename_)~7d23f9.md) — The delegate receives this message when `download` has determined a suggested filename for the downloaded file.
- [`download(_:didCreateDestination:)`](../nsurldownloaddelegate/download(__didcreatedestination_)~cc7e00.md) — Sent when the destination file is created.

### Creating and configuring a download instance

- [`init(request:delegate:)`](init(request_delegate_)~e2743d.md) — Returns an initialized URL download for a URL request and begins to download the data for the request. *(deprecated)*
