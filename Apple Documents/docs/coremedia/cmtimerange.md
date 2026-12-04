---
title: "CMTimeRange"
path: /documentation/coremedia/cmtimerange
url: https://developer.apple.com/documentation/coremedia/cmtimerange
kind: struct
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeRange

*Structure*

A structure that represents a time range.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct CMTimeRange
```

## Topics

### Creating Time Ranges

- [`init()`](cmtimerange/init().md) — Creates an empty time range at zero.
- [`init(start:duration:)`](cmtimerange/init(start_duration_)~eb1e13.md) — Creates a valid time range with a start time and duration.
- [`init(start:end:)`](cmtimerange/init(start_end_)~b3fe15.md) — Creates a valid time range from a start and end time.

### Inspecting Time Ranges

- [`start`](cmtimerange/start.md) — The start time of the time range.
- [`end`](cmtimerange/end.md) — The end time of the time range.
- [`duration`](cmtimerange/duration.md) — The duration of the time range.
- [`isValid`](cmtimerange/isvalid.md) — A Boolean value that indicates whether the time range is valid.
- [`isEmpty`](cmtimerange/isempty.md) — A Boolean value that indicates whether the time range is empty.
- [`isIndefinite`](cmtimerange/isindefinite.md) — A Boolean value that indicates whether the time range is indefinite.

### Finding Elements

- [`containsTime(_:)`](cmtimerange/containstime(__)~cf23bf.md) — Returns a Boolean value that indicates whether the time range contains a time.
- [`containsTimeRange(_:)`](cmtimerange/containstimerange(__)~639f71.md) — Returns a Boolean value that indicates whether the time range contains another time range.

### Combining Time Ranges

- [`intersection(_:)`](cmtimerange/intersection(__)~702b8e.md) — Returns a new time range with the time elements that are common to both this time range and the given time range.
- [`union(_:)`](cmtimerange/union(__)~601923.md) — Returns a new time range with the time elements of both this time range and the given time range.

### Constants

- [`zero`](cmtimerange/zero.md) — A constant for generating an empty time range at zero.
- [`invalid`](cmtimerange/invalid.md) — A constant for generating an invalid time range.

### Operators

- [`!=(_:_:)`](cmtimerange/!=(____)~9eeaf1.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`CVAttachmentValueRepresentable`](../corevideo/cvattachmentvaluerepresentable.md) — Allows Swift types to be used as buffer attachment value.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
