---
title: "URLSessionTask"
path: /documentation/foundation/urlsessiontask
url: https://developer.apple.com/documentation/foundation/urlsessiontask
kind: class
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URLSessionTask

*Class*

A task, like downloading a specific resource, performed in a URL session.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class URLSessionTask
```

## Mentioned in

- [Uploading data to a website](uploading-data-to-a-website.md)
- [Uploading streams of data](uploading-streams-of-data.md)

## Overview

The [`URLSessionTask`](urlsessiontask.md) class is the base class for tasks in a URL session. Tasks are always part of a session; you create a task by calling one of the task creation methods on a [`URLSession`](urlsession.md) instance. The method you call determines the type of task.

- Use [`URLSession`](urlsession.md)‘s [`dataTask(with:)`](urlsession/datatask(with_)-10dy7~23d6c9.md) and related methods to create [`URLSessionDataTask`](urlsessiondatatask.md) instances. Data tasks request a resource, returning the server’s response as one or more `NSData` objects in memory. They are supported in default, ephemeral, and shared sessions, but are not supported in background sessions.
- Use [`URLSession`](urlsession.md)‘s [`uploadTask(with:from:)`](urlsession/uploadtask(with_from_)~0628bc.md) and related methods to create [`URLSessionUploadTask`](urlsessionuploadtask.md) instances. Upload tasks are like data tasks, except that they make it easier to provide a request body so you can upload data before retrieving the server’s response. Additionally, upload tasks are supported in background sessions.
- Use [`URLSession`](urlsession.md)’s [`downloadTask(with:)`](urlsession/downloadtask(with_)-1onj~2a5115.md) and related methods to create [`URLSessionDownloadTask`](urlsessiondownloadtask.md) instances. Download tasks download a resource directly to a file on disk. Download tasks are supported in any type of session.
- Use [`URLSession`](urlsession.md)’s [`streamTask(withHostName:port:)`](urlsession/streamtask(withhostname_port_)~dcc57a.md) or [`streamTask(with:)`](urlsession/streamtask(with_)~bcc7e7.md) to create [`URLSessionStreamTask`](urlsessionstreamtask.md) instances. Stream tasks establish a TCP/IP connection from a host name and port or a net service object.

After you create a task, you start it by calling its [`resume()`](urlsessiontask/resume().md) method. The session then maintains a strong reference to the task until the request finishes or fails; you don’t need to maintain a reference to the task unless it’s useful for your app’s internal bookkeeping.

> **Note**
>
>  All task properties support key-value observing.

## Topics

### Controlling the task state

- [`cancel()`](urlsessiontask/cancel().md) — Cancels the task.
- [`resume()`](urlsessiontask/resume().md) — Resumes the task, if it is suspended.
- [`suspend()`](urlsessiontask/suspend().md) — Temporarily suspends a task.
- [`state`](urlsessiontask/state-swift.property.md) — The current state of the task—active, suspended, in the process of being canceled, or completed.
- [`URLSessionTask.State`](urlsessiontask/state-swift.enum.md) — Constants for determining the current state of a task.
- [`priority`](urlsessiontask/priority.md) — The relative priority at which you’d like a host to handle the task, specified as a floating point value between `0.0` (lowest priority) and `1.0` (highest priority).
- [URL session task priority](url-session-task-priority.md) — Constants for providing task priority hints to a host, used with the [`priority`](urlsessiontask/priority.md) property.

### Obtaining task progress

- [`progress`](urlsessiontask/progress.md) — A representation of the overall task progress.
- [`countOfBytesExpectedToReceive`](urlsessiontask/countofbytesexpectedtoreceive.md) — The number of bytes that the task expects to receive in the response body.
- [`countOfBytesReceived`](urlsessiontask/countofbytesreceived.md) — The number of bytes that the task has received from the server in the response body.
- [`countOfBytesExpectedToSend`](urlsessiontask/countofbytesexpectedtosend.md) — The number of bytes that the task expects to send in the request body.
- [`countOfBytesSent`](urlsessiontask/countofbytessent.md) — The number of bytes that the task has sent to the server in the request body.
- [`NSURLSessionTransferSizeUnknown`](nsurlsessiontransfersizeunknown.md) — The total size of the transfer cannot be determined.

### Obtaining general task information

- [`currentRequest`](urlsessiontask/currentrequest.md) — The URL request object currently being handled by the task.
- [`originalRequest`](urlsessiontask/originalrequest.md) — The original request object passed when the task was created.
- [`response`](urlsessiontask/response.md) — The server’s response to the currently active request.
- [`taskDescription`](urlsessiontask/taskdescription.md) — An app-provided string value for the current task.
- [`taskIdentifier`](urlsessiontask/taskidentifier.md) — An identifier uniquely identifying the task within a given session.
- [`error`](urlsessiontask/error.md) — An error object that indicates why the task failed.

### Determining task behavior

- [`prefersIncrementalDelivery`](urlsessiontask/prefersincrementaldelivery.md) — A Boolean value that determines whether to deliver a partial response body in increments.

### Using a task-specific delegate

- [`delegate`](urlsessiontask/delegate.md) — A delegate specific to the task.
- [`URLSessionTaskDelegate`](urlsessiontaskdelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle task-level events.

### Scheduling tasks

- [`countOfBytesClientExpectsToReceive`](urlsessiontask/countofbytesclientexpectstoreceive.md) — A best-guess upper bound on the number of bytes the client expects to receive.
- [`countOfBytesClientExpectsToSend`](urlsessiontask/countofbytesclientexpectstosend.md) — A best-guess upper bound on the number of bytes the client expects to send.
- [`NSURLSessionTransferSizeUnknown`](nsurlsessiontransfersizeunknown.md) — The total size of the transfer cannot be determined.
- [`earliestBeginDate`](urlsessiontask/earliestbegindate.md) — The earliest date at which the network load should begin.

### Deprecated

- [`init()`](urlsessiontask/init().md) — Initializes an empty URL sesson task. *(deprecated)*
- [`new()`](urlsessiontask/new().md) — Creates a new URL session task. *(deprecated)*

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`URLSessionDataTask`](urlsessiondatatask.md) — A URL session task that returns downloaded data directly to the app in memory.
- [`URLSessionDownloadTask`](urlsessiondownloadtask.md) — A URL session task that stores downloaded data to a file.
- [`URLSessionStreamTask`](urlsessionstreamtask.md) — A URL session task that is stream-based.
- [`URLSessionWebSocketTask`](urlsessionwebsockettask.md) — A URL session task that communicates over the WebSockets protocol standard.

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

### Essentials

- [Fetching website data into memory](fetching-website-data-into-memory.md) — Receive data directly into memory by creating a data task from a URL session.
- [Analyzing HTTP traffic with Instruments](analyzing-http-traffic-with-instruments.md) — Measure HTTP-based network performance and usage of your apps.
- [`URLSession`](urlsession.md) — An object that coordinates a group of related, network data transfer tasks.
