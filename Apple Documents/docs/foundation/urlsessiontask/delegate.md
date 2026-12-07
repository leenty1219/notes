---
title: "delegate"
path: /documentation/foundation/urlsessiontask/delegate
url: https://developer.apple.com/documentation/foundation/urlsessiontask/delegate
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# delegate

*Instance Property*

A delegate specific to the task.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
var delegate: (any URLSessionTaskDelegate)? { get set }
```

## Discussion

This task-specific delegate receives messages from the task before the session’s [`delegate`](../urlsession/delegate.md) receives them. This is similar to the behavior of the `delegate` parameter used by the asychronous methods in [`URLSession`](../urlsession.md) like [`bytes(for:delegate:)`](../urlsession/bytes(for_delegate_)~539ea9.md) and [`data(for:delegate:)`](../urlsession/data(for_delegate_)~5688fa.md).

## See Also

### Using a task-specific delegate

- [`URLSessionTaskDelegate`](../urlsessiontaskdelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle task-level events.
