---
title: "CFBinaryHeapCallBacks"
path: /documentation/corefoundation/cfbinaryheapcallbacks
url: https://developer.apple.com/documentation/corefoundation/cfbinaryheapcallbacks
kind: struct
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBinaryHeapCallBacks

*Structure*

Structure containing the callbacks for values for a `CFBinaryHeap` object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CFBinaryHeapCallBacks
```

## Topics

### Initializers

- [`init()`](cfbinaryheapcallbacks/init().md)
- [`init(version:retain:release:copyDescription:compare:)`](cfbinaryheapcallbacks/init(version_retain_release_copydescription_compare_)~bb9353.md)

### Instance Properties

- [`compare`](cfbinaryheapcallbacks/compare.md) — The callback used to compare values in the binary heap in some operations. This field cannot be `NULL`.
- [`copyDescription`](cfbinaryheapcallbacks/copydescription.md) — Callback function used to get a description of a value in a binary heap.
- [`release`](cfbinaryheapcallbacks/release.md) — Callback function used to release a value before it is removed from a binary heap.
- [`retain`](cfbinaryheapcallbacks/retain.md) — Callback function used to retain a value being added to a binary heap.
- [`version`](cfbinaryheapcallbacks/version.md) — The version number of the structure type being passed in as a parameter to the `CFBinaryHeap` creation functions. This structure is version `0`.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Data Types

- [`CFBinaryHeapCompareContext`](cfbinaryheapcomparecontext.md) — Not used.
