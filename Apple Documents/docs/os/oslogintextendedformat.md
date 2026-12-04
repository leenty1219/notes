---
title: "OSLogIntExtendedFormat"
path: /documentation/os/oslogintextendedformat
url: https://developer.apple.com/documentation/os/oslogintextendedformat
kind: enum
module: os
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# OSLogIntExtendedFormat

*Enumeration*

Options for expanding bit rate information stored as an int during logging.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
enum OSLogIntExtendedFormat
```

## Topics

### Expansion Options

- [`OSLogIntExtendedFormat.bitrate`](oslogintextendedformat/bitrate.md)
- [`OSLogIntExtendedFormat.bitrateIEC`](oslogintextendedformat/bitrateiec.md)
- [`OSLogIntExtendedFormat.byteCount`](oslogintextendedformat/bytecount.md)
- [`OSLogIntExtendedFormat.byteCountIEC`](oslogintextendedformat/bytecountiec.md)

### Enumeration Cases

- [`OSLogIntExtendedFormat.secondsSince1970`](oslogintextendedformat/secondssince1970.md)

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Value Interpolation

- [`OSLogInterpolation`](osloginterpolation.md) — A container for the elements of a log message.
