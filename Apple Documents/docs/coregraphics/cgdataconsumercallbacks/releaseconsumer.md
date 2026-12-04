---
title: "releaseConsumer"
path: /documentation/coregraphics/cgdataconsumercallbacks/releaseconsumer
url: https://developer.apple.com/documentation/coregraphics/cgdataconsumercallbacks/releaseconsumer
kind: property
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# releaseConsumer

*Instance Property*

A pointer to a function that handles clean-up for the data consumer, or `NULL`.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var releaseConsumer: CGDataConsumerReleaseInfoCallback?
```

## Discussion

For more information, see [`CGDataConsumerReleaseInfoCallback`](../cgdataconsumerreleaseinfocallback.md).

## See Also

### Instance Properties

- [`putBytes`](putbytes.md) — A pointer to a function that copies data to the data consumer. For more information, see [`CGDataConsumerPutBytesCallback`](../cgdataconsumerputbytescallback.md).
