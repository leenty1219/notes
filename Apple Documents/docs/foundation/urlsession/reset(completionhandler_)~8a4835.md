---
title: "reset(completionHandler:)"
path: /documentation/foundation/urlsession/reset(completionhandler:)
url: https://developer.apple.com/documentation/foundation/urlsession/reset(completionhandler:)
kind: method
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# reset(completionHandler:)

*Instance Method*

Empties all cookies, caches and credential stores, removes disk files, flushes in-progress downloads to disk, and ensures that future requests occur on a new socket.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func reset(completionHandler: @escaping @Sendable () -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
func reset() async
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `completionHandler`: The completion handler to call when the reset operation is complete. This handler is executed on the delegate queue.

## See Also

### Managing the session

- [`finishTasksAndInvalidate()`](finishtasksandinvalidate().md) — Invalidates the session, allowing any outstanding tasks to finish.
- [`flush(completionHandler:)`](flush(completionhandler_)~5de67e.md) — Flushes cookies and credentials to disk, clears transient caches, and ensures that future requests occur on a new TCP connection.
- [`getTasksWithCompletionHandler(_:)`](gettaskswithcompletionhandler(__)~e45315.md) — Asynchronously calls a completion callback with all data, upload, and download tasks in a session.
- [`getAllTasks(completionHandler:)`](getalltasks(completionhandler_)~3cb536.md) — Asynchronously calls a completion callback with all tasks in a session
- [`invalidateAndCancel()`](invalidateandcancel().md) — Cancels all outstanding tasks and then invalidates the session.
- [`sessionDescription`](sessiondescription.md) — An app-defined descriptive label for the session.
