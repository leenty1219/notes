---
title: "CMBufferHandlers"
path: /documentation/coremedia/cmbufferhandlers
url: https://developer.apple.com/documentation/coremedia/cmbufferhandlers
kind: struct
module: Core Media
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CMBufferHandlers

*Structure*

A structure that stores the handlers that perform buffer operations.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
typedef struct { ... } CMBufferHandlers;
```

## Topics

### Buffer Handlers

- [`compare`](cmbufferhandlers/compare.md) — A handler callback the queue uses to perform an insertion sort of the queue.
- [`CMBufferCompareHandler`](cmbuffercomparehandler.md)
- [`getDuration`](cmbufferhandlers/getduration.md)
- [`getDecodeTimeStamp`](cmbufferhandlers/getdecodetimestamp.md)
- [`getPresentationTimeStamp`](cmbufferhandlers/getpresentationtimestamp.md)
- [`CMBufferGetTimeHandler`](cmbuffergettimehandler.md)
- [`getSize`](cmbufferhandlers/getsize.md)
- [`CMBufferGetSizeHandler`](cmbuffergetsizehandler.md)
- [`isDataReady`](cmbufferhandlers/isdataready.md)
- [`CMBufferGetBooleanHandler`](cmbuffergetbooleanhandler.md)
- [`dataBecameReadyNotification`](cmbufferhandlers/databecamereadynotification.md)
- [`version`](cmbufferhandlers/version.md) — The version number.

## See Also

### Creating a Queue

- [`CMBufferQueueCreateWithHandlers(_:_:_:_:)`](cmbufferqueuecreatewithhandlers(________)~cf3e8e.md) — Creates a buffer queue with handlers to inspect buffers.
- [`CMBufferQueueCreate(allocator:capacity:callbacks:queueOut:)`](cmbufferqueuecreate(allocator_capacity_callbacks_queueout_)~709bdc.md) — Creates a buffer queue with callbacks to inspect buffers.
- [`CMBufferCallbacks`](cmbuffercallbacks.md) — A structure that stores the callbacks that perform buffer operations.
