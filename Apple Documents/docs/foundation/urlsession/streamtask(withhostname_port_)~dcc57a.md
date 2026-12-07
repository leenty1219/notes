---
title: "streamTask(withHostName:port:)"
path: /documentation/foundation/urlsession/streamtask(withhostname:port:)
url: https://developer.apple.com/documentation/foundation/urlsession/streamtask(withhostname:port:)
kind: method
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# streamTask(withHostName:port:)

*Instance Method*

Creates a task that establishes a bidirectional TCP/IP connection to a specified hostname and port.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func streamTask(withHostName hostname: String, port: Int) -> URLSessionStreamTask
```

## Parameters

- `hostname`: The hostname of the connection endpoint.
- `port`: The port of the connection endpoint.

## Return Value

The new session stream task.

## Discussion

After you create the task, you must start it by calling its [`resume()`](../urlsessiontask/resume().md) method.

## See Also

### Adding stream tasks to a session

- [`streamTask(with:)`](streamtask(with_)~bcc7e7.md) — Creates a task that establishes a bidirectional TCP/IP connection using a specified network service. *(deprecated)*
- [`URLSessionStreamTask`](../urlsessionstreamtask.md) — A URL session task that is stream-based.
- [`URLSessionStreamDelegate`](../urlsessionstreamdelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle task-level events specific to stream tasks.
