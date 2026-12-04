---
title: "log(_:)"
path: /documentation/os/logger/log(_:)
url: https://developer.apple.com/documentation/os/logger/log(_:)
kind: method
module: os
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+"
---

# log(_:)

*Instance Method*

Writes a message to the log using the default log type.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+

```swift
func log(_ message: OSLogMessage)
```

## Parameters

- `message`: The interpolated string that the logger writes to the log. Each of the message’s interpolations can specify individual formatting and privacy options. For more information, see [Message Argument Formatters](../message-argument-formatters.md).

## Discussion

> **Important**
>
>  Don’t create an instance of [`OSLogMessage`](../oslogmessage.md). Instead, provide an interpolated string as the `message` parameter and the system converts it automatically.

Use this method to write messages using the [`default`](../oslogtype/default.md) log level to both the in-memory and on-disk log stores. This method is functionally equivalent to the [`notice(_:)`](notice(__)~3013bf.md) method.

## See Also

### Logging a Message

- [`log(level:_:)`](log(level___)~bdc59a.md) — Writes a message to the log using the specified log type.
- [`OSLogType`](../oslogtype.md) — The various log levels that the unified logging system provides.
- [`OSLogMessage`](../oslogmessage.md) — An object that represents a log message.
