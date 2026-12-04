---
title: "CGDataConsumerRelease"
path: /documentation/coregraphics/cgdataconsumerrelease
url: https://developer.apple.com/documentation/coregraphics/cgdataconsumerrelease
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGDataConsumerRelease

*Function*

Decrements the retain count of a data consumer.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern void CGDataConsumerRelease(CGDataConsumerRef consumer);
```

## Parameters

- `consumer`: The data consumer to release.

## Discussion

This function is equivalent to [`CFRelease`](../corefoundation/cfrelease.md), except that it does not cause an error if the `consumer` parameter is `NULL`.

## See Also

### Retaining and Releasing Data Consumers

- [`CGDataConsumerRetain`](cgdataconsumerretain.md) — Increments the retain count of a data consumer.
