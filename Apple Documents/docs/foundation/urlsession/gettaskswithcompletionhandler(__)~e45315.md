---
title: "getTasksWithCompletionHandler(_:)"
path: /documentation/foundation/urlsession/gettaskswithcompletionhandler(_:)
url: https://developer.apple.com/documentation/foundation/urlsession/gettaskswithcompletionhandler(_:)
kind: method
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# getTasksWithCompletionHandler(_:)

*Instance Method*

Asynchronously calls a completion callback with all data, upload, and download tasks in a session.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func getTasksWithCompletionHandler(_ completionHandler: @escaping @Sendable ([URLSessionDataTask], [URLSessionUploadTask], [URLSessionDownloadTask]) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
var tasks: ([URLSessionDataTask], [URLSessionUploadTask], [URLSessionDownloadTask]) { get async }
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `completionHandler`: The completion handler to call with the list of tasks. This handler is executed on the delegate queue.

## Discussion

The arrays passed to the completion handler contain any tasks that you have created within the session, not including any tasks that have been invalidated after completing, failing, or being cancelled.

## See Also

### Managing the session

- [`finishTasksAndInvalidate()`](finishtasksandinvalidate().md) — Invalidates the session, allowing any outstanding tasks to finish.
- [`flush(completionHandler:)`](flush(completionhandler_)~5de67e.md) — Flushes cookies and credentials to disk, clears transient caches, and ensures that future requests occur on a new TCP connection.
- [`getAllTasks(completionHandler:)`](getalltasks(completionhandler_)~3cb536.md) — Asynchronously calls a completion callback with all tasks in a session
- [`invalidateAndCancel()`](invalidateandcancel().md) — Cancels all outstanding tasks and then invalidates the session.
- [`reset(completionHandler:)`](reset(completionhandler_)~8a4835.md) — Empties all cookies, caches and credential stores, removes disk files, flushes in-progress downloads to disk, and ensures that future requests occur on a new socket.
- [`sessionDescription`](sessiondescription.md) — An app-defined descriptive label for the session.
