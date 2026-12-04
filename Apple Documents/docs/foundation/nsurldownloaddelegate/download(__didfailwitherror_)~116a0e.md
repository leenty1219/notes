---
title: "download(_:didFailWithError:)"
path: /documentation/foundation/nsurldownloaddelegate/download(_:didfailwitherror:)
url: https://developer.apple.com/documentation/foundation/nsurldownloaddelegate/download(_:didfailwitherror:)
kind: method
module: Foundation
platforms: "macOS 10.2+"
---

# download(_:didFailWithError:)

*Instance Method*

Sent if the download fails or if an I/O error occurs when the file is written to disk.

**Availability:** macOS 10.2+

```swift
optional func download(_ download: NSURLDownload, didFailWithError error: any Error)
```

## Parameters

- `download`: The URL download object sending the message.
- `error`: The error that caused the failure of the download.

## Discussion

Any partially downloaded file will be deleted.

### Special Considerations

Once the delegate receives this message, it will receive no further messages for `download`.

## See Also

### Download Completion

- [`downloadDidFinish(_:)`](downloaddidfinish(__)~e6071e.md) — Sent when a download object has completed downloading successfully and has written its results to disk.
