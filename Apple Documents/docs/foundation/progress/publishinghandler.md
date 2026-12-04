---
title: "Progress.PublishingHandler"
path: /documentation/foundation/progress/publishinghandler
url: https://developer.apple.com/documentation/foundation/progress/publishinghandler
kind: typealias
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# Progress.PublishingHandler

*Type Alias*

A block that the system calls when an observed progress object matches the subscription.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
typealias PublishingHandler = @Sendable (Progress) -> Progress.UnpublishingHandler?
```

## Parameters

- `progress`: The proxy to the observed progress object.

## Return Value

An optional block that the system invokes when the observed progress object invokes [`unpublish()`](unpublish().md), the publishing process terminates, or you invoke [`removeSubscriber(_:)`](removesubscriber(__)~94a88a.md).

## See Also

### Observing and Controlling File Progress by Other Processes

- [`addSubscriber(forFileURL:withPublishingHandler:)`](addsubscriber(forfileurl_withpublishinghandler_)~108d94.md) — Registers a file URL to hear about the progress of a file operation.
- [`removeSubscriber(_:)`](removesubscriber(__)~94a88a.md) — Removes a proxy progress object that the add subscriber method returns.
- [`isOld`](isold.md) — A Boolean value that indicates when the observed progress object invokes the publish method before you subscribe to it.
- [`Progress.UnpublishingHandler`](unpublishinghandler.md) — A block that the system calls when an observed progress object terminates the subscription.
