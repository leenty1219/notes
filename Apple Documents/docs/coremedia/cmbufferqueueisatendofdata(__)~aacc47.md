---
title: "CMBufferQueueIsAtEndOfData(_:)"
path: /documentation/coremedia/cmbufferqueueisatendofdata(_:)
url: https://developer.apple.com/documentation/coremedia/cmbufferqueueisatendofdata(_:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMBufferQueueIsAtEndOfData(_:)

*Function*

Returns a Boolean value that indicates whether a buffer queue has its end-of-data marker set, and is now empty.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMBufferQueueIsAtEndOfData(_ queue: CMBufferQueue) -> Bool
```

## Parameters

- `queue`: The `CMBufferQueue` being interrogated.

## Return Value

A Boolean indicating whether the `CMBufferQueue` has been marked with EndOfData, and is now empty.If queue is `NULL`, true is returned (a NULL queue is considered to be empty, and permanently at EndOfData).

## See Also

### Inspecting a Queue

- [`CMBufferQueueIsEmpty(_:)`](cmbufferqueueisempty(__)~bba376.md) — Returns a Boolean value that indicates whether a buffer queue is empty.
- [`CMBufferQueueGetBufferCount(_:)`](cmbufferqueuegetbuffercount(__)~13d4a4.md) — Gets the number of buffers in the queue.
- [`CMBufferQueueGetTotalSize(_:)`](cmbufferqueuegettotalsize(__)~6a2ca6.md) — Gets the total size of all sample buffers of a buffer queue.
- [`CMBufferQueueGetHead(_:)`](cmbufferqueuegethead(__)~f8d218.md) — Retrieves the next buffer from a queue, but doesn’t remove it. *(deprecated)*
- [`CMBufferQueueContainsEndOfData(_:)`](cmbufferqueuecontainsendofdata(__)~5f6baa.md) — Returns a Boolean value that indicates whether a buffer queue has its end-of-data marker set.
