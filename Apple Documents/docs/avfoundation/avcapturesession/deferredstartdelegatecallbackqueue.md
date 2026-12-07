---
title: "deferredStartDelegateCallbackQueue"
path: /documentation/avfoundation/avcapturesession/deferredstartdelegatecallbackqueue
url: https://developer.apple.com/documentation/avfoundation/avcapturesession/deferredstartdelegatecallbackqueue
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# deferredStartDelegateCallbackQueue

*Instance Property*

The dispatch queue on which the session calls deferred start delegate methods.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
var deferredStartDelegateCallbackQueue: dispatch_queue_t? { get }
```

## Discussion

Call the [`setDeferredStartDelegate(_:deferredStartDelegateCallbackQueue:)`](setdeferredstartdelegate(__deferredstartdelegatecallbackqueue_)~5e0165.md) method to specify the dispatch queue on which to call the deferred start delegate methods.

## See Also

### Configuring deferred start

- [`isManualDeferredStartSupported`](ismanualdeferredstartsupported.md) — A `BOOL` value that indicates whether the session supports manually running deferred start.
- [`automaticallyRunsDeferredStart`](automaticallyrunsdeferredstart.md) — A Boolean value that indicates whether deferred start runs automatically.
- [`runDeferredStartWhenNeeded()`](rundeferredstartwhenneeded().md) — Tells the session to run deferred start when appropriate.
- [`deferredStartDelegate`](deferredstartdelegate.md) — A delegate object that observes events about deferred start.
- [`setDeferredStartDelegate(_:deferredStartDelegateCallbackQueue:)`](setdeferredstartdelegate(__deferredstartdelegatecallbackqueue_)~5e0165.md) — Sets a delegate object for the session to call when performing deferred start.
- [`AVCaptureSessionDeferredStartDelegate`](../avcapturesessiondeferredstartdelegate.md) — A protocol that defines the interface to respond to events about a capture session’s deferred start.
