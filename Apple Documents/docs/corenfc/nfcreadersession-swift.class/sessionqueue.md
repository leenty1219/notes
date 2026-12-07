---
title: "sessionQueue"
path: /documentation/corenfc/nfcreadersession-swift.class/sessionqueue
url: https://developer.apple.com/documentation/corenfc/nfcreadersession-swift.class/sessionqueue
kind: property
module: Core NFC
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# sessionQueue

*Instance Property*

The queue on which the reader session delegate callbacks and completion block handlers are dispatched.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```swift
var sessionQueue: dispatch_queue_t { get }
```

## See Also

### Working with a Session

- [`delegate`](delegate.md) — The delegate of the reader session.
