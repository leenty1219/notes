---
title: "taskIdentifier"
path: /documentation/foundation/urlsessiontask/taskidentifier
url: https://developer.apple.com/documentation/foundation/urlsessiontask/taskidentifier
kind: property
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# taskIdentifier

*Instance Property*

An identifier uniquely identifying the task within a given session.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var taskIdentifier: Int { get }
```

## Discussion

This value is unique only within the context of a single session; tasks in other sessions may have the same [`taskIdentifier`](taskidentifier.md) value.

## See Also

### Obtaining general task information

- [`currentRequest`](currentrequest.md) — The URL request object currently being handled by the task.
- [`originalRequest`](originalrequest.md) — The original request object passed when the task was created.
- [`response`](response.md) — The server’s response to the currently active request.
- [`taskDescription`](taskdescription.md) — An app-provided string value for the current task.
- [`error`](error.md) — An error object that indicates why the task failed.
