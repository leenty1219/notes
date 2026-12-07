---
title: "Progress.UnpublishingHandler"
path: /documentation/foundation/progress/unpublishinghandler
url: https://developer.apple.com/documentation/foundation/progress/unpublishinghandler
kind: typealias
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# Progress.UnpublishingHandler

*Type Alias*

A block that the system calls when an observed progress object terminates the subscription.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
typealias UnpublishingHandler = @Sendable () -> Void
```

## See Also

### Observing and Controlling File Progress by Other Processes

- [`addSubscriber(forFileURL:withPublishingHandler:)`](addsubscriber(forfileurl_withpublishinghandler_)~108d94.md) — Registers a file URL to hear about the progress of a file operation.
- [`removeSubscriber(_:)`](removesubscriber(__)~94a88a.md) — Removes a proxy progress object that the add subscriber method returns.
- [`isOld`](isold.md) — A Boolean value that indicates when the observed progress object invokes the publish method before you subscribe to it.
- [`Progress.PublishingHandler`](publishinghandler.md) — A block that the system calls when an observed progress object matches the subscription.
