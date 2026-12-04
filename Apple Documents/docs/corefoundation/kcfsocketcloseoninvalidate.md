---
title: "kCFSocketCloseOnInvalidate"
path: /documentation/corefoundation/kcfsocketcloseoninvalidate
url: https://developer.apple.com/documentation/corefoundation/kcfsocketcloseoninvalidate
kind: var
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# kCFSocketCloseOnInvalidate

*Global Variable*

When enabled using [`CFSocketSetSocketFlags(_:_:)`](cfsocketsetsocketflags(____)~1f17b3.md), the native socket associated with a CFSocket object is closed when the CFSocket object is invalidated. When disabled, the native socket remains open. This option is enabled by default.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var kCFSocketCloseOnInvalidate: CFOptionFlags { get }
```

## See Also

### Constants

- [`kCFSocketAutomaticallyReenableReadCallBack`](kcfsocketautomaticallyreenablereadcallback.md)
- [`kCFSocketAutomaticallyReenableAcceptCallBack`](kcfsocketautomaticallyreenableacceptcallback.md)
- [`kCFSocketAutomaticallyReenableDataCallBack`](kcfsocketautomaticallyreenabledatacallback.md)
- [`kCFSocketAutomaticallyReenableWriteCallBack`](kcfsocketautomaticallyreenablewritecallback.md)
- [`kCFSocketLeaveErrors`](kcfsocketleaveerrors.md)
