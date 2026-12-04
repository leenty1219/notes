---
title: "getAllTasks(completionHandler:)"
path: /documentation/foundation/urlsession/getalltasks(completionhandler:)
url: https://developer.apple.com/documentation/foundation/urlsession/getalltasks(completionhandler:)
kind: method
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# getAllTasks(completionHandler:)

*Instance Method*

Asynchronously calls a completion callback with all tasks in a session

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func getAllTasks(completionHandler: @escaping @Sendable ([URLSessionTask]) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
var allTasks: [URLSessionTask] { get async }
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `completionHandler`: The completion handler to call with the list of tasks.

## See Also

### Managing the session

- [`finishTasksAndInvalidate()`](finishtasksandinvalidate().md) — Invalidates the session, allowing any outstanding tasks to finish.
- [`flush(completionHandler:)`](flush(completionhandler_)~5de67e.md) — Flushes cookies and credentials to disk, clears transient caches, and ensures that future requests occur on a new TCP connection.
- [`getTasksWithCompletionHandler(_:)`](gettaskswithcompletionhandler(__)~e45315.md) — Asynchronously calls a completion callback with all data, upload, and download tasks in a session.
- [`invalidateAndCancel()`](invalidateandcancel().md) — Cancels all outstanding tasks and then invalidates the session.
- [`reset(completionHandler:)`](reset(completionhandler_)~8a4835.md) — Empties all cookies, caches and credential stores, removes disk files, flushes in-progress downloads to disk, and ensures that future requests occur on a new socket.
- [`sessionDescription`](sessiondescription.md) — An app-defined descriptive label for the session.
