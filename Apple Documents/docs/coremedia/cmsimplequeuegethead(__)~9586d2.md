---
title: "CMSimpleQueueGetHead(_:)"
path: /documentation/coremedia/cmsimplequeuegethead(_:)
url: https://developer.apple.com/documentation/coremedia/cmsimplequeuegethead(_:)
kind: func
module: Core Media
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSimpleQueueGetHead(_:)

*Function*

Returns the element at the head of the queue.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMSimpleQueueGetHead(_ queue: CMSimpleQueue) -> UnsafeRawPointer?
```

## Parameters

- `queue`: The queue from which to get the head element. Must not be `NULL`.

## Return Value

The head element.  `NULL` if the queue was empty, or if there was some other error.

## Discussion

If the queue is empty, the function returns `NULL`.

## See Also

### Inspecting Queues

- [`CMSimpleQueueGetCapacity(_:)`](cmsimplequeuegetcapacity(__)~e2fe87.md) — Returns the number of elements that the queue can hold.
- [`CMSimpleQueueGetCount(_:)`](cmsimplequeuegetcount(__)~5ae5cd.md) — Returns the number of elements currently in the queue.
