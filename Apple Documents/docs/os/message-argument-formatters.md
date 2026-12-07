---
title: "Message Argument Formatters"
path: /documentation/os/message-argument-formatters
url: https://developer.apple.com/documentation/os/message-argument-formatters
kind: collectionGroup
module: os
---

# Message Argument Formatters

*API Collection*

Manage the privacy and presentation of the message’s interpolated values using type-aware formatters.

## Topics

### Privacy Options

- [`OSLogPrivacy`](oslogprivacy.md) — The privacy options that determine when to redact or display values in log messages.

### Value Formatters

- [`OSLogBoolFormat`](oslogboolformat.md) — The formatting options for Boolean values.
- [`OSLogIntegerFormatting`](oslogintegerformatting.md) — The formatting options for integer values.
- [`OSLogInt32ExtendedFormat`](oslogint32extendedformat.md) — The formatting options for 32-bit integer values.
- [`OSLogFloatFormatting`](oslogfloatformatting.md) — The formatting options for double and floating-point numbers.
- [`OSLogPointerFormat`](oslogpointerformat.md) — The formatting options for pointer data.

### Value Interpolation

- [`OSLogInterpolation`](osloginterpolation.md) — A container for the elements of a log message.
- [`OSLogIntExtendedFormat`](oslogintextendedformat.md) — Options for expanding bit rate information stored as an int during logging.

### String Alignment

- [`OSLogStringAlignment`](oslogstringalignment.md) — The alignment options for interpolated strings.

## See Also

### Log Messages

- [`Logger`](logger.md) — An object for writing interpolated string messages to the unified logging system.
- [`OSLogType`](oslogtype.md) — The various log levels that the unified logging system provides.
