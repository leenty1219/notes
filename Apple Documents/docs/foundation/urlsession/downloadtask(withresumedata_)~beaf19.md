---
title: "downloadTask(withResumeData:)"
path: /documentation/foundation/urlsession/downloadtask(withresumedata:)
url: https://developer.apple.com/documentation/foundation/urlsession/downloadtask(withresumedata:)
kind: method
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# downloadTask(withResumeData:)

*Instance Method*

Creates a download task to resume a previously canceled or failed download.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func downloadTask(withResumeData resumeData: Data) -> URLSessionDownloadTask
```

## Parameters

- `resumeData`: A data object that provides the data necessary to resume a download.

## Return Value

The new session download task.

## Mentioned in

- [Pausing and resuming downloads](../pausing-and-resuming-downloads.md)

## Discussion

After you create the task, you must start it by calling its [`resume()`](../urlsessiontask/resume().md) method.

This method is equivalent to the [`downloadTask(withResumeData:completionHandler:)`](downloadtask(withresumedata_completionhandler_)~4cac9f.md) with a `nil` completion handler. For detailed usage information, including ways to obtain a resume data object, see that method.

## See Also

### Adding download tasks to a session

- [`downloadTask(with:)`](downloadtask(with_)-1onj~2a5115.md) — Creates a download task that retrieves the contents of the specified URL and saves the results to a file.
- [`downloadTask(with:completionHandler:)`](downloadtask(with_completionhandler_)-7cuje~99768d.md) — Creates a download task that retrieves the contents of the specified URL, saves the results to a file, and calls a handler upon completion.
- [`downloadTask(with:)`](downloadtask(with_)-3fb7s~1129c5.md) — Creates a download task that retrieves the contents of a URL based on the specified URL request object and saves the results to a file.
- [`downloadTask(with:completionHandler:)`](downloadtask(with_completionhandler_)-4a84s~797ae1.md) — Creates a download task that retrieves the contents of a URL based on the specified URL request object, saves the results to a file, and calls a handler upon completion.
- [`downloadTask(withResumeData:completionHandler:)`](downloadtask(withresumedata_completionhandler_)~4cac9f.md) — Creates a download task to resume a previously canceled or failed download and calls a handler upon completion.
- [`URLSessionDownloadTask`](../urlsessiondownloadtask.md) — A URL session task that stores downloaded data to a file.
- [`URLSessionDownloadDelegate`](../urlsessiondownloaddelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle task-level events specific to download tasks.
