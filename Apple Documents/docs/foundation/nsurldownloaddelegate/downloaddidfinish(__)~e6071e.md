---
title: "downloadDidFinish(_:)"
path: /documentation/foundation/nsurldownloaddelegate/downloaddidfinish(_:)
url: https://developer.apple.com/documentation/foundation/nsurldownloaddelegate/downloaddidfinish(_:)
kind: method
module: Foundation
platforms: "macOS 10.2+"
---

# downloadDidFinish(_:)

*Instance Method*

Sent when a download object has completed downloading successfully and has written its results to disk.

**Availability:** macOS 10.2+

```swift
optional func downloadDidFinish(_ download: NSURLDownload)
```

## Parameters

- `download`: The URL download object sending the message.

## Discussion

The delegate will receive no further messages for `download`.

## See Also

### Download Completion

- [`download(_:didFailWithError:)`](download(__didfailwitherror_)~116a0e.md) — Sent if the download fails or if an I/O error occurs when the file is written to disk.
