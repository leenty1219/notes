---
title: "accommodatePresentedItemEviction(completionHandler:)"
path: /documentation/foundation/nsfilepresenter/accommodatepresenteditemeviction(completionhandler:)
url: https://developer.apple.com/documentation/foundation/nsfilepresenter/accommodatepresenteditemeviction(completionhandler:)
kind: method
module: Foundation
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, visionOS 1.1+"
---

# accommodatePresentedItemEviction(completionHandler:)

*Instance Method*

Given that something in the system is waiting to evict the presented file or directory, do whatever it takes to ensure that the eviction will succeed and that the receiver’s application will behave properly when the eviction has happened, and then invoke the completion handler. This must include calling +[NSFileCoordinator removeFilePresenter:]. You may instead prevent eviction by passing the completion handler a meaningful error.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, visionOS 1.1+

```swift
optional func accommodatePresentedItemEviction(completionHandler: @escaping @Sendable ((any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

```swift
optional func accommodatePresentedItemEviction() async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

## Discussion

If this method is not implemented, eviction will fail.
