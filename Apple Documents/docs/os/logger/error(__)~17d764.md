---
title: "error(_:)"
path: /documentation/os/logger/error(_:)
url: https://developer.apple.com/documentation/os/logger/error(_:)
kind: method
module: os
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+"
---

# error(_:)

*Instance Method*

Writes information about an error to the log.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+

```swift
func error(_ message: OSLogMessage)
```

## Parameters

- `message`: The interpolated string that the logger writes to the log. Each of the message’s interpolations can specify individual formatting and privacy options. For more information, see [Message Argument Formatters](../message-argument-formatters.md).

## Discussion

> **Important**
>
>  Don’t create an instance of [`OSLogMessage`](../oslogmessage.md). Instead, provide an interpolated string as the `message` parameter and the system converts it automatically.

Use this method to write messages with the [`error`](../oslogtype/error.md) log level to both the in-memory and on-disk log stores.

## See Also

### Logging a Scoped Message

- [`notice(_:)`](notice(__)~3013bf.md) — Writes a message to the log using the default log type.
- [`debug(_:)`](debug(__)~78e53d.md) — Writes a debug message to the log.
- [`trace(_:)`](trace(__)~07526e.md) — Writes a trace message to the log.
- [`info(_:)`](info(__)~986638.md) — Writes an informative message to the log.
- [`warning(_:)`](warning(__)~0101cb.md) — Writes information about a warning to the log.
- [`fault(_:)`](fault(__)~20d2a6.md) — Writes a message to the log about a bug that occurs when your app executes.
- [`critical(_:)`](critical(__)~dea458.md) — Writes a message to the log about a critical event in your app’s execution.
