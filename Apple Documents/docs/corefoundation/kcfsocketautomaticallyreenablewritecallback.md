---
title: "kCFSocketAutomaticallyReenableWriteCallBack"
path: /documentation/corefoundation/kcfsocketautomaticallyreenablewritecallback
url: https://developer.apple.com/documentation/corefoundation/kcfsocketautomaticallyreenablewritecallback
kind: var
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# kCFSocketAutomaticallyReenableWriteCallBack

*Global Variable*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var kCFSocketAutomaticallyReenableWriteCallBack: CFOptionFlags { get }
```

## Discussion

When enabled using [`CFSocketSetSocketFlags(_:_:)`](cfsocketsetsocketflags(____)~1f17b3.md), the write callback is called every time more data can be written to the socket. When disabled, the write callback is called only the next time data can be written. The write callback is not automatically reenabled by default.

## See Also

### Constants

- [`kCFSocketAutomaticallyReenableReadCallBack`](kcfsocketautomaticallyreenablereadcallback.md)
- [`kCFSocketAutomaticallyReenableAcceptCallBack`](kcfsocketautomaticallyreenableacceptcallback.md)
- [`kCFSocketAutomaticallyReenableDataCallBack`](kcfsocketautomaticallyreenabledatacallback.md)
- [`kCFSocketLeaveErrors`](kcfsocketleaveerrors.md)
- [`kCFSocketCloseOnInvalidate`](kcfsocketcloseoninvalidate.md) — When enabled using [`CFSocketSetSocketFlags(_:_:)`](cfsocketsetsocketflags(____)~1f17b3.md), the native socket associated with a CFSocket object is closed when the CFSocket object is invalidated. When disabled, the native socket remains ...
