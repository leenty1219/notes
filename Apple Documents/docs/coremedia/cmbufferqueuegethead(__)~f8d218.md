---
title: "CMBufferQueueGetHead(_:)"
path: /documentation/coremedia/cmbufferqueuegethead(_:)
url: https://developer.apple.com/documentation/coremedia/cmbufferqueuegethead(_:)
kind: func
module: Core Media
platforms: "iOS 4.0+ (deprecated 18.0), iPadOS 4.0+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.7+ (deprecated 15.0), tvOS 9.0+ (deprecated 18.0), visionOS 1.0+ (deprecated 2.0), watchOS 6.0+ (deprecated 11.0)"
---

# CMBufferQueueGetHead(_:)

*Function*

Retrieves the next buffer from a queue, but doesn’t remove it.

**Availability:** iOS 4.0+ (deprecated 18.0), iPadOS 4.0+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.7+ (deprecated 15.0), tvOS 9.0+ (deprecated 18.0), visionOS 1.0+ (deprecated 2.0), watchOS 6.0+ (deprecated 11.0)

```swift
func CMBufferQueueGetHead(_ queue: CMBufferQueue) -> CMBuffer?
```

## Parameters

- `queue`: The CMBufferQueue from which to retrieve a buffer.

## Return Value

The buffer. Will be `NULL` if the queue is empty.

## Discussion

This follows Core Foundation “Get” semantics – it does not retain the returned buffer. Note that with non-FIFO queues it’s not guaranteed that the next dequeue will return this particular buffer (if an intervening Enqueue adds a buffer that will dequeue next).

## See Also

### Inspecting a Queue

- [`CMBufferQueueIsEmpty(_:)`](cmbufferqueueisempty(__)~bba376.md) — Returns a Boolean value that indicates whether a buffer queue is empty.
- [`CMBufferQueueGetBufferCount(_:)`](cmbufferqueuegetbuffercount(__)~13d4a4.md) — Gets the number of buffers in the queue.
- [`CMBufferQueueGetTotalSize(_:)`](cmbufferqueuegettotalsize(__)~6a2ca6.md) — Gets the total size of all sample buffers of a buffer queue.
- [`CMBufferQueueContainsEndOfData(_:)`](cmbufferqueuecontainsendofdata(__)~5f6baa.md) — Returns a Boolean value that indicates whether a buffer queue has its end-of-data marker set.
- [`CMBufferQueueIsAtEndOfData(_:)`](cmbufferqueueisatendofdata(__)~aacc47.md) — Returns a Boolean value that indicates whether a buffer queue has its end-of-data marker set, and is now empty.
