---
title: "OSSignpostType"
path: /documentation/os/ossignposttype
url: https://developer.apple.com/documentation/os/ossignposttype
kind: struct
module: os
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# OSSignpostType

*Structure*

The different kinds of signpost.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct OSSignpostType
```

## Topics

### Specifying Signpost Types

- [`begin`](ossignposttype/begin.md) — A signpost that marks the start of a time interval of interest in your code.
- [`end`](ossignposttype/end.md) — A signpost that marks the end of a time interval of interest in your code.
- [`event`](ossignposttype/event.md) — A signpost that marks an event in your code.

### Creating Signpost Types

- [`init(rawValue:)`](ossignposttype/init(rawvalue_)~856649.md) — Creates a signpost from a raw integer value.
- [`init(_:)`](ossignposttype/init(__)~00a2b9.md) — Creates a signpost from a raw integer value.

### Inspecting Signpost Types

- [`rawValue`](ossignposttype/rawvalue.md) — An integer value that represents the role of a signpost.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Measure Events

- [Recording Performance Data](recording-performance-data.md) — Add signposts to record interesting time-based events.
- [`OSSignposter`](ossignposter.md) — An object for measuring task performance using the unified logging system.
- [Legacy Signpost Symbols](legacy-signpost-symbols.md) — Migrate your code away from using these legacy symbols.
- [`os_signpost_id_t`](os_signpost_id_t.md) — An identifier you use to distinguish between signposts that have the same name and destination log.
