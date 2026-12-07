---
title: "OSLogBoolFormat"
path: /documentation/os/oslogboolformat
url: https://developer.apple.com/documentation/os/oslogboolformat
kind: enum
module: os
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+"
---

# OSLogBoolFormat

*Enumeration*

The formatting options for Boolean values.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+

```swift
enum OSLogBoolFormat
```

## Mentioned in

- [Generating Log Messages from Your Code](generating-log-messages-from-your-code.md)

## Topics

### Getting the Boolean Format Options

- [`OSLogBoolFormat.truth`](oslogboolformat/truth.md) — An option to format Boolean values as true or false strings.
- [`OSLogBoolFormat.answer`](oslogboolformat/answer.md) — An option to format Boolean values as yes or no strings.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Value Formatters

- [`OSLogIntegerFormatting`](oslogintegerformatting.md) — The formatting options for integer values.
- [`OSLogInt32ExtendedFormat`](oslogint32extendedformat.md) — The formatting options for 32-bit integer values.
- [`OSLogFloatFormatting`](oslogfloatformatting.md) — The formatting options for double and floating-point numbers.
- [`OSLogPointerFormat`](oslogpointerformat.md) — The formatting options for pointer data.
