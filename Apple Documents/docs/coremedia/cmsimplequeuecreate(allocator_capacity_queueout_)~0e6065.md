---
title: "CMSimpleQueueCreate(allocator:capacity:queueOut:)"
path: /documentation/coremedia/cmsimplequeuecreate(allocator:capacity:queueout:)
url: https://developer.apple.com/documentation/coremedia/cmsimplequeuecreate(allocator:capacity:queueout:)
kind: func
module: Core Media
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSimpleQueueCreate(allocator:capacity:queueOut:)

*Function*

Creates a queue that has the specified capacity.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMSimpleQueueCreate(allocator: CFAllocator?, capacity: Int32, queueOut: UnsafeMutablePointer<CMSimpleQueue?>) -> OSStatus
```

## Parameters

- `allocator`: Allocator used to allocate storage for the queue.
- `capacity`: Capacity of the queue (maximum number of elements holdable at any given time). Required (must not be `0`). Must be a positive value.
- `queueOut`: On output, a reference to the newly created queue. Must not be `NULL`.

## Return Value

A result code. See [Simple Queue Error Codes](simple-queue-errors.md).

## Discussion

On return, the caller owns the returned `CMSimpleQueue`, and must release it when done with it.
