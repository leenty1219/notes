---
title: "Process.TerminationReason"
path: /documentation/foundation/process/terminationreason-swift.enum
url: https://developer.apple.com/documentation/foundation/process/terminationreason-swift.enum
kind: enum
module: Foundation
platforms: "macOS 10.6+"
---

# Process.TerminationReason

*Enumeration*

Constants that specify the termination reason values that the system returns.

**Availability:** macOS 10.6+

```swift
enum TerminationReason
```

## Topics

### Constants

- [`Process.TerminationReason.exit`](terminationreason-swift.enum/exit.md) — The task exited normally.
- [`Process.TerminationReason.uncaughtSignal`](terminationreason-swift.enum/uncaughtsignal.md) — The task exited due to an uncaught signal.

### Initializers

- [`init(rawValue:)`](terminationreason-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Working with constants

- [`QualityOfService`](../qualityofservice.md) — Constants that indicate the nature and importance of work to the system.
