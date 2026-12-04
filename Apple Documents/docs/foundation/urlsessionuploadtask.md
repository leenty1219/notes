---
title: "URLSessionUploadTask"
path: /documentation/foundation/urlsessionuploadtask
url: https://developer.apple.com/documentation/foundation/urlsessionuploadtask
kind: class
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URLSessionUploadTask

*Class*

A URL session task that uploads data to the network in a request body.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class URLSessionUploadTask
```

## Mentioned in

- [Pausing and resuming uploads](pausing-and-resuming-uploads.md)
- [Uploading data to a website](uploading-data-to-a-website.md)
- [Uploading streams of data](uploading-streams-of-data.md)

## Overview

The [`URLSessionUploadTask`](urlsessionuploadtask.md) class is a subclass of [`URLSessionDataTask`](urlsessiondatatask.md), which in turn is a concrete subclass of [`URLSessionTask`](urlsessiontask.md). The methods associated with the [`URLSessionUploadTask`](urlsessionuploadtask.md) class are documented in [`URLSessionTask`](urlsessiontask.md).

Upload tasks are used for making HTTP requests that require a request body (such as `POST` or `PUT`). They behave similarly to data tasks, but you create them by calling different methods on the session that are designed to make it easier to provide the content to upload. As with data tasks, if the server provides a response, upload tasks return that response as one or more `NSData` objects in memory.

> **Note**
>
>  Unlike data tasks, you can use upload tasks to upload content in the background.

When you create an upload task, you provide a [`URLRequest`](urlrequest.md) instance that contains any additional headers that you might need to send alongside the upload, such as the content type, content disposition, and so on. In iOS, when you create an upload task for a file in a background session, the system copies that file to a temporary location and streams data from there.

While the upload is in progress, the task calls the session delegate’s [`urlSession(_:task:didSendBodyData:totalBytesSent:totalBytesExpectedToSend:)`](urlsessiontaskdelegate/urlsession(__task_didsendbodydata_totalbytessent_totalbytesexpectedtosend_)~ee6808.md) method periodically to provide you with status information.

When the upload phase of the request finishes, the task behaves like a data task, calling methods on the session delegate to provide you with the server’s response—headers, status code, content data, and so on.

## Topics

### Initializers

- [`init()`](urlsessionuploadtask/init().md) *(deprecated)*

### Instance Methods

- [`cancel(byProducingResumeData:)`](urlsessionuploadtask/cancel(byproducingresumedata_)~3b2466.md) — Cancels an upload and calls the completion handler with resume data for later use. resumeData will be nil if the server does not support the latest resumable uploads Internet-Draft from the HTTP Working Group, found at https://datatracke...

### Type Methods

- [`new()`](urlsessionuploadtask/new().md) *(deprecated)*

## Relationships

### Inherits From

- [`URLSessionDataTask`](urlsessiondatatask.md) — A URL session task that returns downloaded data directly to the app in memory.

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

### Adding upload tasks to a session

- [Building a resumable upload server with SwiftNIO](building-a-resumable-upload-server-with-swiftnio.md) — Support HTTP resumable upload protocol in SwiftNIO by translating resumable uploads to regular uploads.
- [`uploadTask(with:from:)`](urlsession/uploadtask(with_from_)~0628bc.md) — Creates a task that performs an HTTP request for the specified URL request object and uploads the provided data.
- [`uploadTask(with:from:completionHandler:)`](urlsession/uploadtask(with_from_completionhandler_)~102747.md) — Creates a task that performs an HTTP request for the specified URL request object, uploads the provided data, and calls a handler upon completion.
- [`uploadTask(with:fromFile:)`](urlsession/uploadtask(with_fromfile_)~6b26fe.md) — Creates a task that performs an HTTP request for uploading the specified file.
- [`uploadTask(with:fromFile:completionHandler:)`](urlsession/uploadtask(with_fromfile_completionhandler_)~0ea544.md) — Creates a task that performs an HTTP request for uploading the specified file, then calls a handler upon completion.
- [`uploadTask(withStreamedRequest:)`](urlsession/uploadtask(withstreamedrequest_)~8d8153.md) — Creates a task that performs an HTTP request for uploading data based on the specified URL request.
- [`uploadTask(withResumeData:)`](urlsession/uploadtask(withresumedata_)~eb1944.md) — Creates an upload task from a resume data blob. Requires the server to support the latest resumable uploads Internet-Draft from the HTTP Working Group, found at https://datatracker.ietf.org/doc/draft-ietf-httpbis-resumable-upload/ If res...
- [`uploadTask(withResumeData:completionHandler:)`](urlsession/uploadtask(withresumedata_completionhandler_)~c1418c.md) — Creates a URLSessionUploadTask from a resume data blob. If resuming from an upload file, the file must still exist and be unmodified.
- [`URLSessionDataDelegate`](urlsessiondatadelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle task-level events specific to data and upload tasks.
