---
title: "AVCaptureSessionDeferredStartDelegate"
path: /documentation/avfoundation/avcapturesessiondeferredstartdelegate
url: https://developer.apple.com/documentation/avfoundation/avcapturesessiondeferredstartdelegate
kind: protocol
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# AVCaptureSessionDeferredStartDelegate

*Protocol*

A protocol that defines the interface to respond to events about a capture session’s deferred start.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
protocol AVCaptureSessionDeferredStartDelegate : NSObjectProtocol
```

## Topics

### Responding to deferred start events

- [`sessionDidRunDeferredStart(_:)`](avcapturesessiondeferredstartdelegate/sessiondidrundeferredstart(__)~810b64.md) — This method gets called by the session when deferred start has finished running.
- [`sessionWillRunDeferredStart(_:)`](avcapturesessiondeferredstartdelegate/sessionwillrundeferredstart(__)~e5f331.md) — This method gets called by the session when deferred start is about to run.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Configuring deferred start

- [`isManualDeferredStartSupported`](avcapturesession/ismanualdeferredstartsupported.md) — A `BOOL` value that indicates whether the session supports manually running deferred start.
- [`automaticallyRunsDeferredStart`](avcapturesession/automaticallyrunsdeferredstart.md) — A Boolean value that indicates whether deferred start runs automatically.
- [`runDeferredStartWhenNeeded()`](avcapturesession/rundeferredstartwhenneeded().md) — Tells the session to run deferred start when appropriate.
- [`deferredStartDelegate`](avcapturesession/deferredstartdelegate.md) — A delegate object that observes events about deferred start.
- [`deferredStartDelegateCallbackQueue`](avcapturesession/deferredstartdelegatecallbackqueue.md) — The dispatch queue on which the session calls deferred start delegate methods.
- [`setDeferredStartDelegate(_:deferredStartDelegateCallbackQueue:)`](avcapturesession/setdeferredstartdelegate(__deferredstartdelegatecallbackqueue_)~5e0165.md) — Sets a delegate object for the session to call when performing deferred start.
