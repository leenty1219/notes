---
title: "CMBufferQueueGetTotalSize(_:)"
path: /documentation/coremedia/cmbufferqueuegettotalsize(_:)
url: https://developer.apple.com/documentation/coremedia/cmbufferqueuegettotalsize(_:)
kind: func
module: Core Media
platforms: "iOS 7.1+, iPadOS 7.1+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMBufferQueueGetTotalSize(_:)

*Function*

Gets the total size of all sample buffers of a buffer queue.

**Availability:** iOS 7.1+, iPadOS 7.1+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMBufferQueueGetTotalSize(_ queue: CMBufferQueue) -> Int
```

## Discussion

The total size of the `CMBufferQueue` is the sum of all the individual buffer sizes, as reported by the `getTotalSize` callback (provided to [`CMBufferQueueCreate(allocator:capacity:callbacks:queueOut:)`](cmbufferqueuecreate(allocator_capacity_callbacks_queueout_)~709bdc.md)).

This function returns 0 if there are no buffers in the queue.

## See Also

### Inspecting a Queue

- [`CMBufferQueueIsEmpty(_:)`](cmbufferqueueisempty(__)~bba376.md) — Returns a Boolean value that indicates whether a buffer queue is empty.
- [`CMBufferQueueGetBufferCount(_:)`](cmbufferqueuegetbuffercount(__)~13d4a4.md) — Gets the number of buffers in the queue.
- [`CMBufferQueueGetHead(_:)`](cmbufferqueuegethead(__)~f8d218.md) — Retrieves the next buffer from a queue, but doesn’t remove it. *(deprecated)*
- [`CMBufferQueueContainsEndOfData(_:)`](cmbufferqueuecontainsendofdata(__)~5f6baa.md) — Returns a Boolean value that indicates whether a buffer queue has its end-of-data marker set.
- [`CMBufferQueueIsAtEndOfData(_:)`](cmbufferqueueisatendofdata(__)~aacc47.md) — Returns a Boolean value that indicates whether a buffer queue has its end-of-data marker set, and is now empty.
