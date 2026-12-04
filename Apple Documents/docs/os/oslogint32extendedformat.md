---
title: "OSLogInt32ExtendedFormat"
path: /documentation/os/oslogint32extendedformat
url: https://developer.apple.com/documentation/os/oslogint32extendedformat
kind: enum
module: os
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+"
---

# OSLogInt32ExtendedFormat

*Enumeration*

The formatting options for 32-bit integer values.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+

```swift
enum OSLogInt32ExtendedFormat
```

## Mentioned in

- [Generating Log Messages from Your Code](generating-log-messages-from-your-code.md)

## Topics

### Getting the Formats

- [`OSLogInt32ExtendedFormat.ipv4Address`](oslogint32extendedformat/ipv4address.md) — A format that displays a 32-bit integer as an IPv4 address.
- [`OSLogInt32ExtendedFormat.secondsSince1970`](oslogint32extendedformat/secondssince1970.md) — A format that displays a 32-bit integer as a date.
- [`OSLogInt32ExtendedFormat.darwinErrno`](oslogint32extendedformat/darwinerrno.md) — A format that displays a 32-bit integer as a Darwin error number.
- [`OSLogInt32ExtendedFormat.darwinMode`](oslogint32extendedformat/darwinmode.md) — A format that displays a 32-bit integer as a Darwin file mode.
- [`OSLogInt32ExtendedFormat.darwinSignal`](oslogint32extendedformat/darwinsignal.md) — A format that displays a 32-bit integer as a Darwin signal.
- [`OSLogInt32ExtendedFormat.bitrate`](oslogint32extendedformat/bitrate.md) — A format that displays a 32-bit integer as a bit rate.
- [`OSLogInt32ExtendedFormat.bitrateIEC`](oslogint32extendedformat/bitrateiec.md) — A format that displays a 32-bit integer as an IEC bit rate.
- [`OSLogInt32ExtendedFormat.byteCount`](oslogint32extendedformat/bytecount.md) — A format that displays a 32-bit integer as bytes.
- [`OSLogInt32ExtendedFormat.byteCountIEC`](oslogint32extendedformat/bytecountiec.md) — A format that displays a 32-bit integer as IEC bytes.
- [`OSLogInt32ExtendedFormat.truth`](oslogint32extendedformat/truth.md) — A format that displays a 32-bit integer as true or false.
- [`OSLogInt32ExtendedFormat.answer`](oslogint32extendedformat/answer.md) — A format that displays a 32-bit integer as yes or no.

### Enumeration Cases

- [`OSLogInt32ExtendedFormat.machErrno`](oslogint32extendedformat/macherrno.md)

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Value Formatters

- [`OSLogBoolFormat`](oslogboolformat.md) — The formatting options for Boolean values.
- [`OSLogIntegerFormatting`](oslogintegerformatting.md) — The formatting options for integer values.
- [`OSLogFloatFormatting`](oslogfloatformatting.md) — The formatting options for double and floating-point numbers.
- [`OSLogPointerFormat`](oslogpointerformat.md) — The formatting options for pointer data.
