---
title: "URLSessionDownloadDelegate"
path: /documentation/foundation/urlsessiondownloaddelegate
url: https://developer.apple.com/documentation/foundation/urlsessiondownloaddelegate
kind: protocol
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URLSessionDownloadDelegate

*Protocol*

A protocol that defines methods that URL session instances call on their delegates to handle task-level events specific to download tasks.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
protocol URLSessionDownloadDelegate : URLSessionTaskDelegate
```

## Mentioned in

- [Downloading files from websites](downloading-files-from-websites.md)
- [Downloading files in the background](downloading-files-in-the-background.md)
- [Fetching website data into memory](fetching-website-data-into-memory.md)

## Overview

In addition to the methods in this protocol, be sure to implement the methods in the [`URLSessionTaskDelegate`](urlsessiontaskdelegate.md) and [`URLSessionDelegate`](urlsessiondelegate.md) protocols to handle events common to all task types and session-level events, respectively.

> **Note**
>
>  An [`URLSession`](urlsession.md) object need not have a delegate. If no delegate is assigned, a system-provided delegate is used, and you must provide a completion callback to obtain the data.

## Topics

### Handling download life cycle changes

- [`urlSession(_:downloadTask:didFinishDownloadingTo:)`](urlsessiondownloaddelegate/urlsession(__downloadtask_didfinishdownloadingto_)~130d41.md) — Tells the delegate that a download task has finished downloading.

### Resuming paused downloads

- [`urlSession(_:downloadTask:didResumeAtOffset:expectedTotalBytes:)`](urlsessiondownloaddelegate/urlsession(__downloadtask_didresumeatoffset_expectedtotalbytes_)~7287a4.md) — Tells the delegate that the download task has resumed downloading.

### Receiving progress updates

- [`urlSession(_:downloadTask:didWriteData:totalBytesWritten:totalBytesExpectedToWrite:)`](urlsessiondownloaddelegate/urlsession(__downloadtask_didwritedata_totalbyteswritten_totalbytesexpectedtowrite_)~185033.md) — Periodically informs the delegate about the download’s progress.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`URLSessionDelegate`](urlsessiondelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle session-level events, like session life cycle changes.
- [`URLSessionTaskDelegate`](urlsessiontaskdelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle task-level events.

## See Also

### Adding download tasks to a session

- [`downloadTask(with:)`](urlsession/downloadtask(with_)-1onj~2a5115.md) — Creates a download task that retrieves the contents of the specified URL and saves the results to a file.
- [`downloadTask(with:completionHandler:)`](urlsession/downloadtask(with_completionhandler_)-7cuje~99768d.md) — Creates a download task that retrieves the contents of the specified URL, saves the results to a file, and calls a handler upon completion.
- [`downloadTask(with:)`](urlsession/downloadtask(with_)-3fb7s~1129c5.md) — Creates a download task that retrieves the contents of a URL based on the specified URL request object and saves the results to a file.
- [`downloadTask(with:completionHandler:)`](urlsession/downloadtask(with_completionhandler_)-4a84s~797ae1.md) — Creates a download task that retrieves the contents of a URL based on the specified URL request object, saves the results to a file, and calls a handler upon completion.
- [`downloadTask(withResumeData:)`](urlsession/downloadtask(withresumedata_)~beaf19.md) — Creates a download task to resume a previously canceled or failed download.
- [`downloadTask(withResumeData:completionHandler:)`](urlsession/downloadtask(withresumedata_completionhandler_)~4cac9f.md) — Creates a download task to resume a previously canceled or failed download and calls a handler upon completion.
- [`URLSessionDownloadTask`](urlsessiondownloadtask.md) — A URL session task that stores downloaded data to a file.
