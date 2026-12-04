---
title: "CFSocket Flags"
path: /documentation/corefoundation/1560944-cfsocket-flags
url: https://developer.apple.com/documentation/corefoundation/1560944-cfsocket-flags
kind: collectionGroup
module: Core Foundation
---

# CFSocket Flags

*API Collection*

Flags that can be set on a CFSocket object to control its behavior.

## Overview

The flags for a CFSocket object are set with [`CFSocketSetSocketFlags(_:_:)`](cfsocketsetsocketflags(____)~1f17b3.md). To immediately enable or disable a callback, use [`CFSocketEnableCallBacks(_:_:)`](cfsocketenablecallbacks(____)~ea5426.md) and [`CFSocketDisableCallBacks(_:_:)`](cfsocketdisablecallbacks(____)~1ab420.md).

## Topics

### Constants

- [`kCFSocketAutomaticallyReenableReadCallBack`](kcfsocketautomaticallyreenablereadcallback.md)
- [`kCFSocketAutomaticallyReenableAcceptCallBack`](kcfsocketautomaticallyreenableacceptcallback.md)
- [`kCFSocketAutomaticallyReenableDataCallBack`](kcfsocketautomaticallyreenabledatacallback.md)
- [`kCFSocketAutomaticallyReenableWriteCallBack`](kcfsocketautomaticallyreenablewritecallback.md)
- [`kCFSocketLeaveErrors`](kcfsocketleaveerrors.md)
- [`kCFSocketCloseOnInvalidate`](kcfsocketcloseoninvalidate.md) — When enabled using [`CFSocketSetSocketFlags(_:_:)`](cfsocketsetsocketflags(____)~1f17b3.md), the native socket associated with a CFSocket object is closed when the CFSocket object is invalidated. When disabled, the native socket remains ...

## See Also

### Constants

- [`CFSocketCallBackType`](cfsocketcallbacktype.md) — Types of socket activity that can cause the callback function of a CFSocket object to be called.
- [`CFSocketError`](cfsocketerror.md) — Error codes for many CFSocket functions.
