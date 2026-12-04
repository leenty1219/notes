---
title: "startSecureConnection()"
path: /documentation/foundation/urlsessionstreamtask/startsecureconnection()
url: https://developer.apple.com/documentation/foundation/urlsessionstreamtask/startsecureconnection()
kind: method
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# startSecureConnection()

*Instance Method*

Completes any enqueued reads and writes, and establishes a secure connection.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func startSecureConnection()
```

## Discussion

Authentication callbacks are sent to the session’s delegate using the [`urlSession(_:task:didReceive:completionHandler:)`](../urlsessiontaskdelegate/urlsession(__task_didreceive_completionhandler_)~864868.md) method.

## See Also

### Starting and stopping secure connections

- [`stopSecureConnection()`](stopsecureconnection().md) — Completes any enqueued reads and writes, and closes the secure connection. *(deprecated)*
