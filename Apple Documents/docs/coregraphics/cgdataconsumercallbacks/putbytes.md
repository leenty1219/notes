---
title: "putBytes"
path: /documentation/coregraphics/cgdataconsumercallbacks/putbytes
url: https://developer.apple.com/documentation/coregraphics/cgdataconsumercallbacks/putbytes
kind: property
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# putBytes

*Instance Property*

A pointer to a function that copies data to the data consumer. For more information, see [`CGDataConsumerPutBytesCallback`](../cgdataconsumerputbytescallback.md).

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var putBytes: CGDataConsumerPutBytesCallback?
```

## See Also

### Instance Properties

- [`releaseConsumer`](releaseconsumer.md) — A pointer to a function that handles clean-up for the data consumer, or `NULL`.
