---
title: "CMTimeMapping"
path: /documentation/coremedia/cmtimemapping
url: https://developer.apple.com/documentation/coremedia/cmtimemapping
kind: struct
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeMapping

*Structure*

A structure that maps a segment of a source time range to a target time range.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct CMTimeMapping
```

## Topics

### Creating a Timebase

- [`init(source:target:)`](cmtimemapping/init(source_target_)~be09e0.md) — Creates a time mapping with a source and target time range.
- [`init()`](cmtimemapping/init().md) — Creates an empty time mapping.

### Accessing Time Ranges

- [`source`](cmtimemapping/source.md) — A time range on the source timeline.
- [`target`](cmtimemapping/target.md) — A time range on the target timeline.

### Type Properties

- [`invalid`](cmtimemapping/invalid.md) — An invalid time mapping.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
