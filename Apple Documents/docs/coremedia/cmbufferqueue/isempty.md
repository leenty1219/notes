---
title: "isEmpty"
path: /documentation/coremedia/cmbufferqueue/isempty
url: https://developer.apple.com/documentation/coremedia/cmbufferqueue/isempty
kind: property
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# isEmpty

*Instance Property*

A Boolean value that indicates whether the queue contains buffers.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var isEmpty: Bool { get }
```

## See Also

### Inspecting a Queue

- [`bufferCount`](buffercount.md) — The count of buffers in the queue.
- [`head`](head.md) — The element at the head of the queue.
- [`containsEndOfData`](containsendofdata.md) — A Boolean value that indicates whether the buffer has its end-of-data state set.
- [`isAtEndOfData`](isatendofdata.md) — A Boolean value that indicates whether that queue is at the end of its data.
