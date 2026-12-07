---
title: "invalidateAndCancel()"
path: /documentation/foundation/urlsession/invalidateandcancel()
url: https://developer.apple.com/documentation/foundation/urlsession/invalidateandcancel()
kind: method
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# invalidateAndCancel()

*Instance Method*

Cancels all outstanding tasks and then invalidates the session.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func invalidateAndCancel()
```

## Discussion

Once invalidated, references to the delegate and callback objects are broken. After invalidation, session objects cannot be reused.

To allow outstanding tasks to run until completion, call [`finishTasksAndInvalidate()`](finishtasksandinvalidate().md) instead.

> **Important**
>
>  Calling this method on the session returned by the [`shared`](shared.md) method has no effect.

## See Also

### Managing the session

- [`finishTasksAndInvalidate()`](finishtasksandinvalidate().md) — Invalidates the session, allowing any outstanding tasks to finish.
- [`flush(completionHandler:)`](flush(completionhandler_)~5de67e.md) — Flushes cookies and credentials to disk, clears transient caches, and ensures that future requests occur on a new TCP connection.
- [`getTasksWithCompletionHandler(_:)`](gettaskswithcompletionhandler(__)~e45315.md) — Asynchronously calls a completion callback with all data, upload, and download tasks in a session.
- [`getAllTasks(completionHandler:)`](getalltasks(completionhandler_)~3cb536.md) — Asynchronously calls a completion callback with all tasks in a session
- [`reset(completionHandler:)`](reset(completionhandler_)~8a4835.md) — Empties all cookies, caches and credential stores, removes disk files, flushes in-progress downloads to disk, and ensures that future requests occur on a new socket.
- [`sessionDescription`](sessiondescription.md) — An app-defined descriptive label for the session.
