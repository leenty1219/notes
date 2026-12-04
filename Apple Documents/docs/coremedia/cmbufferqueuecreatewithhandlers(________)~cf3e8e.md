---
title: "CMBufferQueueCreateWithHandlers(_:_:_:_:)"
path: /documentation/coremedia/cmbufferqueuecreatewithhandlers(_:_:_:_:)
url: https://developer.apple.com/documentation/coremedia/cmbufferqueuecreatewithhandlers(_:_:_:_:)
kind: func
module: Core Media
platforms: "iOS 12.2+, iPadOS 12.2+, Mac Catalyst 13.1+, macOS 10.14.4+, tvOS 12.2+, visionOS 1.0+, watchOS 6.0+"
---

# CMBufferQueueCreateWithHandlers(_:_:_:_:)

*Function*

Creates a buffer queue with handlers to inspect buffers.

**Availability:** iOS 12.2+, iPadOS 12.2+, Mac Catalyst 13.1+, macOS 10.14.4+, tvOS 12.2+, visionOS 1.0+, watchOS 6.0+

```swift
func CMBufferQueueCreateWithHandlers(_ allocator: CFAllocator?, _ capacity: CMItemCount, _ handlers: OpaquePointer, _ queueOut: UnsafeMutablePointer<CMBufferQueue?>) -> OSStatus
```

## See Also

### Creating a Queue

- [`CMBufferQueueCreate(allocator:capacity:callbacks:queueOut:)`](cmbufferqueuecreate(allocator_capacity_callbacks_queueout_)~709bdc.md) — Creates a buffer queue with callbacks to inspect buffers.
- [`CMBufferCallbacks`](cmbuffercallbacks.md) — A structure that stores the callbacks that perform buffer operations.
