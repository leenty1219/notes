---
title: "downloadTask(with:completionHandler:)"
path: /documentation/foundation/urlsession/downloadtask(with:completionhandler:)-4a84s
url: https://developer.apple.com/documentation/foundation/urlsession/downloadtask(with:completionhandler:)-4a84s
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# downloadTask(with:completionHandler:)

*Instance Method*

Creates a download task that retrieves the contents of a URL based on the specified URL request object, saves the results to a file, and calls a handler upon completion.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func downloadTask(with request: URLRequest, completionHandler: @escaping @Sendable (URL?, URLResponse?, (any Error)?) -> Void) -> URLSessionDownloadTask
```

## Parameters

- `request`: A URL request object that provides the URL, cache policy, request type, body data or body stream, and so on.
- `completionHandler`: The completion handler to call when the load request is complete. This handler is executed on the delegate queue.

  If you pass `nil`, only the session delegate methods are called when the task completes, making this method equivalent to the [`downloadTask(with:)`](downloadtask(with_)-3fb7s~1129c5.md) method.

  - **`location`**: The location of a temporary file where the server’s response is stored. You must move this file or open it for reading before your completion handler returns. Otherwise, the file is deleted, and the data is lost.
- **`response`**: An object that provides response metadata, such as HTTP headers and status code. If you are making an HTTP or HTTPS request, the returned object is actually an [`HTTPURLResponse`](../httpurlresponse.md) object.
- **`error`**: An error object that indicates why the request failed, or `nil` if the request was successful.

## Return Value

The new session download task.

## Discussion

By creating a task based on a request object, you can tune various aspects of the task’s behavior, including the cache policy and timeout interval.

By using a completion handler, the task bypasses calls to delegate methods for response and data delivery, and instead provides any resulting [`NSURL`](../nsurl.md), [`URLResponse`](../urlresponse.md), and [`NSError`](../nserror.md) objects inside the completion handler. Delegate methods for handling authentication challenges, however, are still called.

You should pass a `nil` completion handler *only* when creating tasks in sessions whose delegates include a [`urlSession(_:downloadTask:didFinishDownloadingTo:)`](../urlsessiondownloaddelegate/urlsession(__downloadtask_didfinishdownloadingto_)~130d41.md) method.

After you create the task, you must start it by calling its [`resume()`](../urlsessiontask/resume().md) method.

If the request completes successfully, the `location` parameter of the completion handler block contains the location of the temporary file, and the `error` parameter is `nil`. If the request fails, the `location` parameter is `nil` and the `error` parameter contain information about the failure. If a response from the server is received, regardless of whether the request completes successfully or fails, the `response` parameter contains that information.

## See Also

### Adding download tasks to a session

- [`downloadTask(with:)`](downloadtask(with_)-1onj~2a5115.md) — Creates a download task that retrieves the contents of the specified URL and saves the results to a file.
- [`downloadTask(with:completionHandler:)`](downloadtask(with_completionhandler_)-7cuje~99768d.md) — Creates a download task that retrieves the contents of the specified URL, saves the results to a file, and calls a handler upon completion.
- [`downloadTask(with:)`](downloadtask(with_)-3fb7s~1129c5.md) — Creates a download task that retrieves the contents of a URL based on the specified URL request object and saves the results to a file.
- [`downloadTask(withResumeData:)`](downloadtask(withresumedata_)~beaf19.md) — Creates a download task to resume a previously canceled or failed download.
- [`downloadTask(withResumeData:completionHandler:)`](downloadtask(withresumedata_completionhandler_)~4cac9f.md) — Creates a download task to resume a previously canceled or failed download and calls a handler upon completion.
- [`URLSessionDownloadTask`](../urlsessiondownloadtask.md) — A URL session task that stores downloaded data to a file.
- [`URLSessionDownloadDelegate`](../urlsessiondownloaddelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle task-level events specific to download tasks.
