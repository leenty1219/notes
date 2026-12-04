---
title: "DispatchIO.IntervalFlags"
path: /documentation/dispatch/dispatchio/intervalflags
url: https://developer.apple.com/documentation/dispatch/dispatchio/intervalflags
kind: struct
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DispatchIO.IntervalFlags

*Structure*

The desired delivery behavior for interval events.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct IntervalFlags
```

## Topics

### Interval Flags

- [`strictInterval`](intervalflags/strictinterval.md) — Enqueue handlers for a channel at strict intervals regardless of how much data has been read or written.
- [`DISPATCH_IO_STRICT_INTERVAL`](../dispatch_io_strict_interval.md) — Enqueue handlers for a channel at strict intervals regardless of how much data has been read or written.

### Initializing the Type

- [`init(nilLiteral:)`](intervalflags/init(nilliteral_)~b44189.md)

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Managing the File Descriptor

- [`fileDescriptor`](filedescriptor.md) — Returns the file descriptor associated with the specified channel.
- [`setLimit(highWater:)`](setlimit(highwater_)~97ba90.md) — Sets the maximum number of bytes to process before enqueueing a handler block.
- [`setLimit(lowWater:)`](setlimit(lowwater_)~a37bde.md) — Sets the minimum number of bytes to process before enqueueing a handler block.
- [`setInterval(interval:flags:)`](setinterval(interval_flags_)~5aef25.md) — Sets the interval, in nanoseconds, at which to invoke the I/O handlers for the channel.
