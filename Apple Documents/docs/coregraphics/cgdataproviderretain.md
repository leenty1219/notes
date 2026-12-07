---
title: "CGDataProviderRetain"
path: /documentation/coregraphics/cgdataproviderretain
url: https://developer.apple.com/documentation/coregraphics/cgdataproviderretain
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGDataProviderRetain

*Function*

Increments the retain count of a data provider.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern CGDataProviderRefCGDataProviderRetain(CGDataProviderRef provider);
```

## Parameters

- `provider`: The data provider to retain.

## Return Value

The same data provider you passed in as the `provider` parameter.

## Discussion

This function is equivalent to [`CFRetain`](../corefoundation/cfretain.md), except that it does not cause an error if the `provider` parameter is `NULL`.

## See Also

### Retaining and Releasing Data Providers

- [`CGDataProviderRelease`](cgdataproviderrelease.md) — Decrements the retain count of a data provider.
