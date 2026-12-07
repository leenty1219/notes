---
title: "URLSessionStreamDelegate"
path: /documentation/foundation/urlsessionstreamdelegate
url: https://developer.apple.com/documentation/foundation/urlsessionstreamdelegate
kind: protocol
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URLSessionStreamDelegate

*Protocol*

A protocol that defines methods that URL session instances call on their delegates to handle task-level events specific to stream tasks.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
protocol URLSessionStreamDelegate : URLSessionTaskDelegate
```

## Overview

In addition to these methods, be sure to implement the methods in the [`URLSessionTaskDelegate`](urlsessiontaskdelegate.md) and [`URLSessionDelegate`](urlsessiondelegate.md) protocols to handle events common to all task types and session-level events, respectively.

> **Note**
>
> A [`URLSession`](urlsession.md) object need not have a delegate. If no delegate is assigned, a system-provided delegate is used, and you must provide a completion callback to obtain the data.

## Topics

### Handling rerouting

- [`urlSession(_:betterRouteDiscoveredFor:)`](urlsessionstreamdelegate/urlsession(__betterroutediscoveredfor_)~1b0196.md) — Tells the delegate that a better route to the host has been detected for the stream.

### Completing stream capture

- [`urlSession(_:streamTask:didBecome:outputStream:)`](urlsessionstreamdelegate/urlsession(__streamtask_didbecome_outputstream_)~fc13b4.md) — Tells the delegate that the stream task has been completed as a result of the stream task calling the [`captureStreams()`](urlsessionstreamtask/capturestreams().md) method.

### Handling closing events

- [`urlSession(_:readClosedFor:)`](urlsessionstreamdelegate/urlsession(__readclosedfor_)~e75013.md) — Tells the delegate that the read side of the underlying socket has been closed.
- [`urlSession(_:writeClosedFor:)`](urlsessionstreamdelegate/urlsession(__writeclosedfor_)~b6febb.md) — Tells the delegate that the write side of the underlying socket has been closed.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`URLSessionDelegate`](urlsessiondelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle session-level events, like session life cycle changes.
- [`URLSessionTaskDelegate`](urlsessiontaskdelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle task-level events.

## See Also

### Adding stream tasks to a session

- [`streamTask(withHostName:port:)`](urlsession/streamtask(withhostname_port_)~dcc57a.md) — Creates a task that establishes a bidirectional TCP/IP connection to a specified hostname and port.
- [`streamTask(with:)`](urlsession/streamtask(with_)~bcc7e7.md) — Creates a task that establishes a bidirectional TCP/IP connection using a specified network service. *(deprecated)*
- [`URLSessionStreamTask`](urlsessionstreamtask.md) — A URL session task that is stream-based.
