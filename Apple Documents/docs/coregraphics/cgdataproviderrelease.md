---
title: "CGDataProviderRelease"
path: /documentation/coregraphics/cgdataproviderrelease
url: https://developer.apple.com/documentation/coregraphics/cgdataproviderrelease
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGDataProviderRelease

*Function*

Decrements the retain count of a data provider.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern void CGDataProviderRelease(CGDataProviderRef provider);
```

## Parameters

- `provider`: The data provider to release.

## Discussion

This function is equivalent to [`CFRelease`](../corefoundation/cfrelease.md), except that it does not cause an error if the `provider` parameter is `NULL`.

## See Also

### Retaining and Releasing Data Providers

- [`CGDataProviderRetain`](cgdataproviderretain.md) — Increments the retain count of a data provider.
