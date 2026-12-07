---
title: "cancel()"
path: /documentation/foundation/nsurldownload/cancel()
url: https://developer.apple.com/documentation/foundation/nsurldownload/cancel()
kind: method
module: Foundation
platforms: "macOS 10.2+"
---

# cancel()

*Instance Method*

Cancels the receiver’s download and deletes the downloaded file.

**Availability:** macOS 10.2+

```swift
func cancel()
```

## Discussion

This method deletes the partially downloaded file unless you have previously called [`deletesFileUponFailure`](deletesfileuponfailure.md), passing [`false`](../../swift/false.md).
