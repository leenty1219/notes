---
title: "OSLogType"
path: /documentation/os/oslogtype
url: https://developer.apple.com/documentation/os/oslogtype
kind: struct
module: os
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# OSLogType

*Structure*

The various log levels that the unified logging system provides.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct OSLogType
```

## Overview

A log level controls how and when the system writes a message to the unified logging system. To write a message with a specific log level, create a [`Logger`](logger.md) and call its [`log(level:_:)`](logger/log(level___)~bdc59a.md) method. Alternatively, call the method that corresponds to the desired log level, such as [`debug(_:)`](logger/debug(__)~78e53d.md) or [`fault(_:)`](logger/fault(__)~20d2a6.md).

## Topics

### Getting Log Types

- [`debug`](oslogtype/debug.md) — The debug log level.
- [`info`](oslogtype/info.md) — The informative log level.
- [`default`](oslogtype/default.md) — The default log level.
- [`error`](oslogtype/error.md) — The error log level.
- [`fault`](oslogtype/fault.md) — The fault log level.

### Creating a Log Type

- [`init(_:)`](oslogtype/init(__)~00a2b9.md) — Creates a log type from the specified value.
- [`init(rawValue:)`](oslogtype/init(rawvalue_)~856649.md) — Creates a log type from the specified raw value.

### Getting the Raw Value

- [`rawValue`](oslogtype/rawvalue.md) — The log type’s raw value.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Log Messages

- [`Logger`](logger.md) — An object for writing interpolated string messages to the unified logging system.
- [Message Argument Formatters](message-argument-formatters.md) — Manage the privacy and presentation of the message’s interpolated values using type-aware formatters.
