---
title: "deferredStartDelegate"
path: /documentation/avfoundation/avcapturesession/deferredstartdelegate
url: https://developer.apple.com/documentation/avfoundation/avcapturesession/deferredstartdelegate
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# deferredStartDelegate

*Instance Property*

A delegate object that observes events about deferred start.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
var deferredStartDelegate: (any AVCaptureSessionDeferredStartDelegate)? { get }
```

## Discussion

Call the [`setDeferredStartDelegate(_:deferredStartDelegateCallbackQueue:)`](setdeferredstartdelegate(__deferredstartdelegatecallbackqueue_)~5e0165.md) method to set the deferred start delegate for a session.

## See Also

### Configuring deferred start

- [`isManualDeferredStartSupported`](ismanualdeferredstartsupported.md) — A `BOOL` value that indicates whether the session supports manually running deferred start.
- [`automaticallyRunsDeferredStart`](automaticallyrunsdeferredstart.md) — A Boolean value that indicates whether deferred start runs automatically.
- [`runDeferredStartWhenNeeded()`](rundeferredstartwhenneeded().md) — Tells the session to run deferred start when appropriate.
- [`deferredStartDelegateCallbackQueue`](deferredstartdelegatecallbackqueue.md) — The dispatch queue on which the session calls deferred start delegate methods.
- [`setDeferredStartDelegate(_:deferredStartDelegateCallbackQueue:)`](setdeferredstartdelegate(__deferredstartdelegatecallbackqueue_)~5e0165.md) — Sets a delegate object for the session to call when performing deferred start.
- [`AVCaptureSessionDeferredStartDelegate`](../avcapturesessiondeferredstartdelegate.md) — A protocol that defines the interface to respond to events about a capture session’s deferred start.
