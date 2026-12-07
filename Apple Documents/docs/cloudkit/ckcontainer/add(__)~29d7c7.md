---
title: "add(_:)"
path: /documentation/cloudkit/ckcontainer/add(_:)
url: https://developer.apple.com/documentation/cloudkit/ckcontainer/add(_:)
kind: method
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# add(_:)

*Instance Method*

Adds an operation to the container’s queue.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
func add(_ operation: CKOperation)
```

## Parameters

- `operation`: The operation to add to the queue. Make sure you fully configure the operation and have it ready to execute. Don’t change the operation’s configuration after you queue it.

## Discussion

This method adds the operation to a queue that the container manages. The queue’s operations execute on background threads concurrently, and with default priorities. When you add an operation to the queue, its container becomes the current container.
