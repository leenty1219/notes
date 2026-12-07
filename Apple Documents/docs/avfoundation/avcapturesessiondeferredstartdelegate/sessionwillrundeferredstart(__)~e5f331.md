---
title: "sessionWillRunDeferredStart(_:)"
path: /documentation/avfoundation/avcapturesessiondeferredstartdelegate/sessionwillrundeferredstart(_:)
url: https://developer.apple.com/documentation/avfoundation/avcapturesessiondeferredstartdelegate/sessionwillrundeferredstart(_:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# sessionWillRunDeferredStart(_:)

*Instance Method*

This method gets called by the session when deferred start is about to run.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
func sessionWillRunDeferredStart(_ session: AVCaptureSession)
```

## Parameters

- `session`: The [`AVCaptureSession`](../avcapturesession.md) instance that runs the deferred start.

## Discussion

Delegates receive this message when the session has finished the deferred start. This message will be sent regardless of whether the session’s [`automaticallyRunsDeferredStart`](../avcapturesession/automaticallyrunsdeferredstart.md) property is set. See [`setDeferredStartDelegate(_:deferredStartDelegateCallbackQueue:)`](../avcapturesession/setdeferredstartdelegate(__deferredstartdelegatecallbackqueue_)~5e0165.md) documentation for more information.

## See Also

### Responding to deferred start events

- [`sessionDidRunDeferredStart(_:)`](sessiondidrundeferredstart(__)~810b64.md) — This method gets called by the session when deferred start has finished running.
