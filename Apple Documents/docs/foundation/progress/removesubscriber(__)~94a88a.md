---
title: "removeSubscriber(_:)"
path: /documentation/foundation/progress/removesubscriber(_:)
url: https://developer.apple.com/documentation/foundation/progress/removesubscriber(_:)
kind: method
module: Foundation
platforms: "macOS 10.9+"
---

# removeSubscriber(_:)

*Type Method*

Removes a proxy progress object that the add subscriber method returns.

**Availability:** macOS 10.9+

```swift
class func removeSubscriber(_ subscriber: Any)
```

## Parameters

- `subscriber`: The proxy of the progress object to observe.

## Discussion

If the block for [`addSubscriber(forFileURL:withPublishingHandler:)`](addsubscriber(forfileurl_withpublishinghandler_)~108d94.md) returns a closure, the system invokes that closure on the main thread when you invoke [`removeSubscriber(_:)`](removesubscriber(__)~94a88a.md).

## See Also

### Observing and Controlling File Progress by Other Processes

- [`addSubscriber(forFileURL:withPublishingHandler:)`](addsubscriber(forfileurl_withpublishinghandler_)~108d94.md) — Registers a file URL to hear about the progress of a file operation.
- [`isOld`](isold.md) — A Boolean value that indicates when the observed progress object invokes the publish method before you subscribe to it.
- [`Progress.PublishingHandler`](publishinghandler.md) — A block that the system calls when an observed progress object matches the subscription.
- [`Progress.UnpublishingHandler`](unpublishinghandler.md) — A block that the system calls when an observed progress object terminates the subscription.
