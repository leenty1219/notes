---
title: "streamTask(with:)"
path: /documentation/foundation/urlsession/streamtask(with:)
url: https://developer.apple.com/documentation/foundation/urlsession/streamtask(with:)
kind: method
module: Foundation
platforms: "iOS 9.0+ (deprecated 27.2), iPadOS 9.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.11+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# streamTask(with:)

*Instance Method*

Creates a task that establishes a bidirectional TCP/IP connection using a specified network service.

**Availability:** iOS 9.0+ (deprecated 27.2), iPadOS 9.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.11+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
func streamTask(with service: NetService) -> URLSessionStreamTask
```

## Parameters

- `service`: A [`NetService`](../netservice.md) object used to determine the endpoint of the TCP/IP connection. This network service is resolved before any data is read or written to the resulting stream task.

## Return Value

The new session stream task.

## Discussion

After you create the task, you must start it by calling its [`resume()`](../urlsessiontask/resume().md) method.

## See Also

### Adding stream tasks to a session

- [`streamTask(withHostName:port:)`](streamtask(withhostname_port_)~dcc57a.md) — Creates a task that establishes a bidirectional TCP/IP connection to a specified hostname and port.
- [`URLSessionStreamTask`](../urlsessionstreamtask.md) — A URL session task that is stream-based.
- [`URLSessionStreamDelegate`](../urlsessionstreamdelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle task-level events specific to stream tasks.
