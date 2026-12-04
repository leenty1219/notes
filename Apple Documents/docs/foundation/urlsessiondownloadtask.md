---
title: "URLSessionDownloadTask"
path: /documentation/foundation/urlsessiondownloadtask
url: https://developer.apple.com/documentation/foundation/urlsessiondownloadtask
kind: class
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URLSessionDownloadTask

*Class*

A URL session task that stores downloaded data to a file.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class URLSessionDownloadTask
```

## Mentioned in

- [Downloading files from websites](downloading-files-from-websites.md)
- [Pausing and resuming downloads](pausing-and-resuming-downloads.md)
- [Fetching website data into memory](fetching-website-data-into-memory.md)

## Overview

An [`URLSessionDownloadTask`](urlsessiondownloadtask.md) is a concrete subclass of [`URLSessionTask`](urlsessiontask.md), which provides most of the methods for this class.

Download tasks directly write the server’s response data to a temporary file, providing your app with progress updates as data arrives from the server. When you use download tasks in background sessions, these downloads continue even when your app is in the suspended state or otherwise not running.

You can pause (cancel) download tasks and resume them later (assuming the server supports doing so). You can also resume downloads that failed because of network connectivity problems.

### Download delegate behavior

When you use a download task, your delegate receives several callbacks unique to download scenarios.

- During download, the session periodically calls the delegate’s [`urlSession(_:downloadTask:didWriteData:totalBytesWritten:totalBytesExpectedToWrite:)`](urlsessiondownloaddelegate/urlsession(__downloadtask_didwritedata_totalbyteswritten_totalbytesexpectedtowrite_)~185033.md) method with status information.
- Upon successful completion, the session calls the delegate’s [`urlSession(_:downloadTask:didFinishDownloadingTo:)`](urlsessiondownloaddelegate/urlsession(__downloadtask_didfinishdownloadingto_)~130d41.md) method or completion handler. In that method, you must either open the file for reading or move it to a permanent location in your app’s sandbox container directory.
- Upon unsuccessful completion, the session calls the delegate’s [`urlSession(_:task:didCompleteWithError:)`](urlsessiontaskdelegate/urlsession(__task_didcompletewitherror_)~5d4fed.md) method or completion handler. The only errors your delegate receives through the `error` parameter are client-side errors, such as being unable to resolve the hostname or connect to the host. To check for server-side errors, inspect the [`response`](urlsessiontask/response.md) property of the `task` parameter received by this callback.

## Topics

### Canceling a download

- [`cancel(byProducingResumeData:)`](urlsessiondownloadtask/cancel(byproducingresumedata_)~3b2466.md) — Cancels a download and calls a callback with resume data for later use.

### Creating download tasks

- [`init()`](urlsessiondownloadtask/init().md) — Initializes a download task. *(deprecated)*
- [`new()`](urlsessiondownloadtask/new().md) — Creates and initializes a download task. *(deprecated)*

## Relationships

### Inherits From

- [`URLSessionTask`](urlsessiontask.md) — A task, like downloading a specific resource, performed in a URL session.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`ProgressReporting`](progressreporting.md) — An interface for objects that report progress using a single progress instance.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Adding download tasks to a session

- [`downloadTask(with:)`](urlsession/downloadtask(with_)-1onj~2a5115.md) — Creates a download task that retrieves the contents of the specified URL and saves the results to a file.
- [`downloadTask(with:completionHandler:)`](urlsession/downloadtask(with_completionhandler_)-7cuje~99768d.md) — Creates a download task that retrieves the contents of the specified URL, saves the results to a file, and calls a handler upon completion.
- [`downloadTask(with:)`](urlsession/downloadtask(with_)-3fb7s~1129c5.md) — Creates a download task that retrieves the contents of a URL based on the specified URL request object and saves the results to a file.
- [`downloadTask(with:completionHandler:)`](urlsession/downloadtask(with_completionhandler_)-4a84s~797ae1.md) — Creates a download task that retrieves the contents of a URL based on the specified URL request object, saves the results to a file, and calls a handler upon completion.
- [`downloadTask(withResumeData:)`](urlsession/downloadtask(withresumedata_)~beaf19.md) — Creates a download task to resume a previously canceled or failed download.
- [`downloadTask(withResumeData:completionHandler:)`](urlsession/downloadtask(withresumedata_completionhandler_)~4cac9f.md) — Creates a download task to resume a previously canceled or failed download and calls a handler upon completion.
- [`URLSessionDownloadDelegate`](urlsessiondownloaddelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle task-level events specific to download tasks.
