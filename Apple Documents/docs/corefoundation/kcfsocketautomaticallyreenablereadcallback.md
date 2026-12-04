---
title: "kCFSocketAutomaticallyReenableReadCallBack"
path: /documentation/corefoundation/kcfsocketautomaticallyreenablereadcallback
url: https://developer.apple.com/documentation/corefoundation/kcfsocketautomaticallyreenablereadcallback
kind: var
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# kCFSocketAutomaticallyReenableReadCallBack

*Global Variable*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var kCFSocketAutomaticallyReenableReadCallBack: CFOptionFlags { get }
```

## Discussion

When enabled using [`CFSocketSetSocketFlags(_:_:)`](cfsocketsetsocketflags(____)~1f17b3.md), the read callback is called every time the sockets has data to be read. When disabled, the read callback is called only once the next time data are available. The read callback is automatically reenabled by default.

## See Also

### Constants

- [`kCFSocketAutomaticallyReenableAcceptCallBack`](kcfsocketautomaticallyreenableacceptcallback.md)
- [`kCFSocketAutomaticallyReenableDataCallBack`](kcfsocketautomaticallyreenabledatacallback.md)
- [`kCFSocketAutomaticallyReenableWriteCallBack`](kcfsocketautomaticallyreenablewritecallback.md)
- [`kCFSocketLeaveErrors`](kcfsocketleaveerrors.md)
- [`kCFSocketCloseOnInvalidate`](kcfsocketcloseoninvalidate.md) — When enabled using [`CFSocketSetSocketFlags(_:_:)`](cfsocketsetsocketflags(____)~1f17b3.md), the native socket associated with a CFSocket object is closed when the CFSocket object is invalidated. When disabled, the native socket remains ...
