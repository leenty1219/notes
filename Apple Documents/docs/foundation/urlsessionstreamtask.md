---
title: "URLSessionStreamTask"
path: /documentation/foundation/urlsessionstreamtask
url: https://developer.apple.com/documentation/foundation/urlsessionstreamtask
kind: class
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URLSessionStreamTask

*Class*

A URL session task that is stream-based.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class URLSessionStreamTask
```

## Overview

[`URLSessionStreamTask`](urlsessionstreamtask.md) is a concrete subclass of [`URLSessionTask`](urlsessiontask.md). Many of the methods in the [`URLSessionStreamTask`](urlsessionstreamtask.md) class are documented in [`URLSessionTask`](urlsessiontask.md).

The [`URLSessionStreamTask`](urlsessionstreamtask.md) class provides an interface a TCP/IP connection created via [`URLSession`](urlsession.md). Tasks may be created from an [`URLSession`](urlsession.md) using the [`streamTask(withHostName:port:)`](urlsession/streamtask(withhostname_port_)~dcc57a.md) and [`streamTask(with:)`](urlsession/streamtask(with_)~bcc7e7.md) methods. They may also be created as a result of an [`URLSessionDataTask`](urlsessiondatatask.md) being upgraded via the HTTP `Upgrade:` response header and appropriate use of the [`httpShouldUsePipelining`](urlsessionconfiguration/httpshouldusepipelining.md) option of [`URLSessionConfiguration`](urlsessionconfiguration.md).

> **Note**
>
>  See [RFC 2817](https://tools.ietf.org/html/rfc2817) and [RFC 6455](https://tools.ietf.org/html/rfc6455) for information about the `Upgrade:` header.

A [`URLSessionStreamTask`](urlsessionstreamtask.md) object performs asynchronous reads and writes, which are enqueued and executed serially, calling a handler upon completion being on the session delegate queue. If the task is canceled, all enqueued reads and writes will call their completion handlers with an appropriate error.

When working with APIs that accept [`Stream`](stream.md) objects, you can create [`InputStream`](inputstream.md) and [`OutputStream`](outputstream.md) objects from an [`URLSessionStreamTask`](urlsessionstreamtask.md) object by calling the [`captureStreams()`](urlsessionstreamtask/capturestreams().md) method.

> **Note**
>
>  watchOS supports [`URLSessionStreamTask`](urlsessionstreamtask.md) for specific use cases. For more details, see [TN3135: Low-level networking on watchOS](../technotes/tn3135-low-level-networking-on-watchos.md).

## Topics

### Reading and writing data

- [`readData(ofMinLength:maxLength:timeout:completionHandler:)`](urlsessionstreamtask/readdata(ofminlength_maxlength_timeout_completionhandler_)~ebb803.md) — Asynchronously reads a number of bytes from the stream, and calls a handler upon completion.
- [`write(_:timeout:completionHandler:)`](urlsessionstreamtask/write(__timeout_completionhandler_)~fe3615.md) — Asynchronously writes the specified data to the stream, and calls a handler upon completion.

### Capturing streams

- [`captureStreams()`](urlsessionstreamtask/capturestreams().md) — Completes any already enqueued reads and writes, and then invokes the [`urlSession(_:streamTask:didBecome:outputStream:)`](urlsessionstreamdelegate/urlsession(__streamtask_didbecome_outputstream_)~fc13b4.md) delegate message.

### Closing read and write sockets

- [`closeRead()`](urlsessionstreamtask/closeread().md) — Completes any enqueued reads and writes, and then closes the read side of the underlying socket.
- [`closeWrite()`](urlsessionstreamtask/closewrite().md) — Completes any enqueued reads and writes, and then closes the write side of the underlying socket.

### Starting and stopping secure connections

- [`startSecureConnection()`](urlsessionstreamtask/startsecureconnection().md) — Completes any enqueued reads and writes, and establishes a secure connection.
- [`stopSecureConnection()`](urlsessionstreamtask/stopsecureconnection().md) — Completes any enqueued reads and writes, and closes the secure connection. *(deprecated)*

### Initializers

- [`init()`](urlsessionstreamtask/init().md) *(deprecated)*

### Type Methods

- [`new()`](urlsessionstreamtask/new().md) *(deprecated)*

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

### Adding stream tasks to a session

- [`streamTask(withHostName:port:)`](urlsession/streamtask(withhostname_port_)~dcc57a.md) — Creates a task that establishes a bidirectional TCP/IP connection to a specified hostname and port.
- [`streamTask(with:)`](urlsession/streamtask(with_)~bcc7e7.md) — Creates a task that establishes a bidirectional TCP/IP connection using a specified network service. *(deprecated)*
- [`URLSessionStreamDelegate`](urlsessionstreamdelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle task-level events specific to stream tasks.
