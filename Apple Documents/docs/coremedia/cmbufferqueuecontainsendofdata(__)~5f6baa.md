---
title: "CMBufferQueueContainsEndOfData(_:)"
path: /documentation/coremedia/cmbufferqueuecontainsendofdata(_:)
url: https://developer.apple.com/documentation/coremedia/cmbufferqueuecontainsendofdata(_:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMBufferQueueContainsEndOfData(_:)

*Function*

Returns a Boolean value that indicates whether a buffer queue has its end-of-data marker set.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMBufferQueueContainsEndOfData(_ queue: CMBufferQueue) -> Bool
```

## Parameters

- `queue`: CMBufferQueue being interrogated.

## Return Value

A Boolean indicating whether `CMBufferQueue` has been marked with `EndOfData`.

## See Also

### Inspecting a Queue

- [`CMBufferQueueIsEmpty(_:)`](cmbufferqueueisempty(__)~bba376.md) — Returns a Boolean value that indicates whether a buffer queue is empty.
- [`CMBufferQueueGetBufferCount(_:)`](cmbufferqueuegetbuffercount(__)~13d4a4.md) — Gets the number of buffers in the queue.
- [`CMBufferQueueGetTotalSize(_:)`](cmbufferqueuegettotalsize(__)~6a2ca6.md) — Gets the total size of all sample buffers of a buffer queue.
- [`CMBufferQueueGetHead(_:)`](cmbufferqueuegethead(__)~f8d218.md) — Retrieves the next buffer from a queue, but doesn’t remove it. *(deprecated)*
- [`CMBufferQueueIsAtEndOfData(_:)`](cmbufferqueueisatendofdata(__)~aacc47.md) — Returns a Boolean value that indicates whether a buffer queue has its end-of-data marker set, and is now empty.
