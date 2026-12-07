---
title: "kCFSocketAutomaticallyReenableAcceptCallBack"
path: /documentation/corefoundation/kcfsocketautomaticallyreenableacceptcallback
url: https://developer.apple.com/documentation/corefoundation/kcfsocketautomaticallyreenableacceptcallback
kind: var
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# kCFSocketAutomaticallyReenableAcceptCallBack

*Global Variable*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var kCFSocketAutomaticallyReenableAcceptCallBack: CFOptionFlags { get }
```

## Discussion

When enabled using [`CFSocketSetSocketFlags(_:_:)`](cfsocketsetsocketflags(____)~1f17b3.md), the accept callback is called every time someone connects to your socket. When disabled, the accept callback is called only once the next time a new socket connection is accepted. The accept callback is automatically reenabled by default.

## See Also

### Constants

- [`kCFSocketAutomaticallyReenableReadCallBack`](kcfsocketautomaticallyreenablereadcallback.md)
- [`kCFSocketAutomaticallyReenableDataCallBack`](kcfsocketautomaticallyreenabledatacallback.md)
- [`kCFSocketAutomaticallyReenableWriteCallBack`](kcfsocketautomaticallyreenablewritecallback.md)
- [`kCFSocketLeaveErrors`](kcfsocketleaveerrors.md)
- [`kCFSocketCloseOnInvalidate`](kcfsocketcloseoninvalidate.md) — When enabled using [`CFSocketSetSocketFlags(_:_:)`](cfsocketsetsocketflags(____)~1f17b3.md), the native socket associated with a CFSocket object is closed when the CFSocket object is invalidated. When disabled, the native socket remains ...
