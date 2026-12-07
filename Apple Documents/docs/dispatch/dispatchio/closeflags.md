---
title: "DispatchIO.CloseFlags"
path: /documentation/dispatch/dispatchio/closeflags
url: https://developer.apple.com/documentation/dispatch/dispatchio/closeflags
kind: struct
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DispatchIO.CloseFlags

*Structure*

Additional flags to use when closing an I/O channel.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CloseFlags
```

## Topics

### Close Flags

- [`stop`](closeflags/stop.md) — Stop any in-progress read/write operations when closed.

### Initializing the Type

- [`DISPATCH_IO_STOP`](../dispatch_io_stop.md) — Stop any in-progress read and write operations when closed.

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

### Closing the File

- [`close(flags:)`](close(flags_)~8f1b6f.md) — Closes the channel to new read and write operations.
