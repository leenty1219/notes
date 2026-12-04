---
title: "CMSimpleQueueGetCount(_:)"
path: /documentation/coremedia/cmsimplequeuegetcount(_:)
url: https://developer.apple.com/documentation/coremedia/cmsimplequeuegetcount(_:)
kind: func
module: Core Media
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSimpleQueueGetCount(_:)

*Function*

Returns the number of elements currently in the queue.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMSimpleQueueGetCount(_ queue: CMSimpleQueue) -> Int32
```

## Parameters

- `queue`: The queue the function is interrogating. Must not be `NULL`.

## Return Value

The number of elements currently in the queue. Returns `0` if there is an error.

## See Also

### Inspecting Queues

- [`CMSimpleQueueGetHead(_:)`](cmsimplequeuegethead(__)~9586d2.md) — Returns the element at the head of the queue.
- [`CMSimpleQueueGetCapacity(_:)`](cmsimplequeuegetcapacity(__)~e2fe87.md) — Returns the number of elements that the queue can hold.
