---
title: "kCFSocketAutomaticallyReenableDataCallBack"
path: /documentation/corefoundation/kcfsocketautomaticallyreenabledatacallback
url: https://developer.apple.com/documentation/corefoundation/kcfsocketautomaticallyreenabledatacallback
kind: var
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# kCFSocketAutomaticallyReenableDataCallBack

*Global Variable*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var kCFSocketAutomaticallyReenableDataCallBack: CFOptionFlags { get }
```

## Discussion

When enabled using [`CFSocketSetSocketFlags(_:_:)`](cfsocketsetsocketflags(____)~1f17b3.md), the data callback is called every time the socket has read some data. When disabled, the data callback is called only once the next time data are read. The data callback is automatically reenabled by default.

## See Also

### Constants

- [`kCFSocketAutomaticallyReenableReadCallBack`](kcfsocketautomaticallyreenablereadcallback.md)
- [`kCFSocketAutomaticallyReenableAcceptCallBack`](kcfsocketautomaticallyreenableacceptcallback.md)
- [`kCFSocketAutomaticallyReenableWriteCallBack`](kcfsocketautomaticallyreenablewritecallback.md)
- [`kCFSocketLeaveErrors`](kcfsocketleaveerrors.md)
- [`kCFSocketCloseOnInvalidate`](kcfsocketcloseoninvalidate.md) — When enabled using [`CFSocketSetSocketFlags(_:_:)`](cfsocketsetsocketflags(____)~1f17b3.md), the native socket associated with a CFSocket object is closed when the CFSocket object is invalidated. When disabled, the native socket remains ...
