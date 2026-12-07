---
title: "CGDataConsumerRetain"
path: /documentation/coregraphics/cgdataconsumerretain
url: https://developer.apple.com/documentation/coregraphics/cgdataconsumerretain
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGDataConsumerRetain

*Function*

Increments the retain count of a data consumer.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern CGDataConsumerRefCGDataConsumerRetain(CGDataConsumerRef consumer);
```

## Parameters

- `consumer`: The data consumer to retain.

## Return Value

The same data consumer you passed in as the `consumer` parameter.

## Discussion

This function is equivalent to [`CFRetain`](../corefoundation/cfretain.md), except that it does not cause an error if the `consumer` parameter is `NULL`.

## See Also

### Retaining and Releasing Data Consumers

- [`CGDataConsumerRelease`](cgdataconsumerrelease.md) — Decrements the retain count of a data consumer.
