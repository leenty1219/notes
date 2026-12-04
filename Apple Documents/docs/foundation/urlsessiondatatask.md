---
title: "URLSessionDataTask"
path: /documentation/foundation/urlsessiondatatask
url: https://developer.apple.com/documentation/foundation/urlsessiondatatask
kind: class
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URLSessionDataTask

*Class*

A URL session task that returns downloaded data directly to the app in memory.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class URLSessionDataTask
```

## Mentioned in

- [Fetching website data into memory](fetching-website-data-into-memory.md)

## Overview

A [`URLSessionDataTask`](urlsessiondatatask.md) is a concrete subclass of [`URLSessionTask`](urlsessiontask.md). The methods in the [`URLSessionDataTask`](urlsessiondatatask.md) class are documented in [`URLSessionTask`](urlsessiontask.md).

A data task returns data directly to the app (in memory) as one or more `NSData` objects. When you use a data task:

- During upload of the body data (if your app provides any), the session periodically calls its delegate’s [`urlSession(_:task:didSendBodyData:totalBytesSent:totalBytesExpectedToSend:)`](urlsessiontaskdelegate/urlsession(__task_didsendbodydata_totalbytessent_totalbytesexpectedtosend_)~ee6808.md) method with status information.
- After receiving an initial response, the session calls its delegate’s [`urlSession(_:dataTask:didReceive:completionHandler:)`](urlsessiondatadelegate/urlsession(__datatask_didreceive_completionhandler_)~56d4ca.md) method to let you examine the status code and headers, and optionally convert the data task into a download task.
- During the transfer, the session calls its delegate’s [`urlSession(_:dataTask:didReceive:)`](urlsessiondatadelegate/urlsession(__datatask_didreceive_)~465529.md) method to provide your app with the content as it arrives.
- Upon completion, the session calls its delegate’s [`urlSession(_:dataTask:willCacheResponse:completionHandler:)`](urlsessiondatadelegate/urlsession(__datatask_willcacheresponse_completionhandler_)~ca65e4.md) method to let you determine whether the response should be cached.

For examples of using data tasks for fetching and uploading data, see [Fetching website data into memory](fetching-website-data-into-memory.md) and [Uploading data to a website](uploading-data-to-a-website.md).

## Topics

### Initializers

- [`init()`](urlsessiondatatask/init().md) *(deprecated)*

### Type Methods

- [`new()`](urlsessiondatatask/new().md) *(deprecated)*

## Relationships

### Inherits From

- [`URLSessionTask`](urlsessiontask.md) — A task, like downloading a specific resource, performed in a URL session.

### Inherited By

- [`URLSessionUploadTask`](urlsessionuploadtask.md) — A URL session task that uploads data to the network in a request body.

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

### Adding data tasks to a session

- [`dataTask(with:)`](urlsession/datatask(with_)-10dy7~23d6c9.md) — Creates a task that retrieves the contents of the specified URL.
- [`dataTask(with:completionHandler:)`](urlsession/datatask(with_completionhandler_)-52wk8~1102c4.md) — Creates a task that retrieves the contents of the specified URL, then calls a handler upon completion.
- [`dataTask(with:)`](urlsession/datatask(with_)-7jpys~da8fef.md) — Creates a task that retrieves the contents of a URL based on the specified URL request object.
- [`dataTask(with:completionHandler:)`](urlsession/datatask(with_completionhandler_)-e6xv~31e855.md) — Creates a task that retrieves the contents of a URL based on the specified URL request object, and calls a handler upon completion.
- [`URLSessionDataDelegate`](urlsessiondatadelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle task-level events specific to data and upload tasks.
