---
title: "startRunning()"
path: /documentation/avfoundation/avcapturesession/startrunning()
url: https://developer.apple.com/documentation/avfoundation/avcapturesession/startrunning()
kind: method
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+"
---

# startRunning()

*Instance Method*

Starts the flow of data through the capture pipeline.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+

```swift
func startRunning()
```

## Mentioned in

- [Setting up a capture session](../setting-up-a-capture-session.md)

## Discussion

Call this method to start the flow of data from the capture session’s inputs to its outputs. This method is synchronous and blocks until the session starts running or it fails, which it reports by posting an [`runtimeErrorNotification`](runtimeerrornotification.md) notification.

## See Also

### Managing the session life cycle

- [`stopRunning()`](stoprunning().md) — Stops the flow of data through the capture pipeline.
