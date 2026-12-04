---
title: "version"
path: /documentation/coremedia/cmbufferhandlers/version
url: https://developer.apple.com/documentation/coremedia/cmbufferhandlers/version
kind: property
module: Core Media
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# version

*Instance Property*

The version number.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
uintptr_t version;
```

## Discussion

This value must be `1`.

## See Also

### Buffer Handlers

- [`compare`](compare.md) — A handler callback the queue uses to perform an insertion sort of the queue.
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
