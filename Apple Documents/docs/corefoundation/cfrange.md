---
title: "CFRange"
path: /documentation/corefoundation/cfrange
url: https://developer.apple.com/documentation/corefoundation/cfrange
kind: struct
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRange

*Structure*

A structure representing a range of sequential items in a container, such as characters in a buffer or elements in a collection.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CFRange
```

## Topics

### Initializers

- [`init()`](cfrange/init().md)
- [`init(location:length:)`](cfrange/init(location_length_)~4f6824.md)

### Instance Properties

- [`length`](cfrange/length.md) — An integer representing the number of items in the range. For type compatibility with the rest of the system, `LONG_MAX` is the maximum value you should use for length.
- [`location`](cfrange/location.md) — An integer representing the starting location of the range. For type compatibility with the rest of the system, `LONG_MAX` is the maximum value you should use for location.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Data Types

- [`CFIndex`](cfindex.md) — Priority values used for kAXPriorityKey
- [`CFOptionFlags`](cfoptionflags.md) — A bitfield used for passing special allocation and other requests into Core Foundation functions.
