---
title: "BAManagedErrorCodeAssetPackNotFound"
path: /documentation/backgroundassets/bamanagederrorcode/bamanagederrorcodeassetpacknotfound
url: https://developer.apple.com/documentation/backgroundassets/bamanagederrorcode/bamanagederrorcodeassetpacknotfound
kind: case
module: Background Assets
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# BAManagedErrorCodeAssetPackNotFound

*Enumeration Case*

An error code that indicates the system couldn’t find an asset pack with the given identifier.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```occ
BAManagedErrorCodeAssetPackNotFound
```

## Discussion

Refer to the value in `-[NSError userInfo]` for the key [`BAAssetPackIdentifierErrorKey`](../baassetpackidentifiererrorkey.md) for the asset pack’s identifier.

## See Also

### Errors

- [`BAManagedErrorCodeFileNotFound`](bamanagederrorcodefilenotfound.md) — An error code that indicates the system couldn’t find a file at the specified path.
