---
title: "compare"
path: /documentation/coremedia/cmbufferhandlers/compare
url: https://developer.apple.com/documentation/coremedia/cmbufferhandlers/compare
kind: property
module: Core Media
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# compare

*Instance Property*

A handler callback the queue uses to perform an insertion sort of the queue.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
CMBufferCompareHandler compare;
```

## Discussion

The queue invokes this callback when enqueuing buffers to perform an insertion sort. If you don’t provide a handler, the queue defaults to FIFO order.

## See Also

### Buffer Handlers

- [`CMBufferCompareHandler`](../cmbuffercomparehandler.md)
- [`getDuration`](getduration.md)
- [`getDecodeTimeStamp`](getdecodetimestamp.md)
- [`getPresentationTimeStamp`](getpresentationtimestamp.md)
- [`CMBufferGetTimeHandler`](../cmbuffergettimehandler.md)
- [`getSize`](getsize.md)
- [`CMBufferGetSizeHandler`](../cmbuffergetsizehandler.md)
- [`isDataReady`](isdataready.md)
- [`CMBufferGetBooleanHandler`](../cmbuffergetbooleanhandler.md)
- [`dataBecameReadyNotification`](databecamereadynotification.md)
- [`version`](version.md) — The version number.
