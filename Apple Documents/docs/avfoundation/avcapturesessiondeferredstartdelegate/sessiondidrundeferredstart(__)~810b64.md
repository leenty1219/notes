---
title: "sessionDidRunDeferredStart(_:)"
path: /documentation/avfoundation/avcapturesessiondeferredstartdelegate/sessiondidrundeferredstart(_:)
url: https://developer.apple.com/documentation/avfoundation/avcapturesessiondeferredstartdelegate/sessiondidrundeferredstart(_:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# sessionDidRunDeferredStart(_:)

*Instance Method*

This method gets called by the session when deferred start has finished running.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
func sessionDidRunDeferredStart(_ session: AVCaptureSession)
```

## Parameters

- `session`: The [`AVCaptureSession`](../avcapturesession.md) instance that runs the deferred start.

## See Also

### Responding to deferred start events

- [`sessionWillRunDeferredStart(_:)`](sessionwillrundeferredstart(__)~e5f331.md) — This method gets called by the session when deferred start is about to run.
