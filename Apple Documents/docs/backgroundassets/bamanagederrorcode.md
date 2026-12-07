---
title: "BAManagedErrorCode"
path: /documentation/backgroundassets/bamanagederrorcode
url: https://developer.apple.com/documentation/backgroundassets/bamanagederrorcode
kind: enum
module: Background Assets
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# BAManagedErrorCode

*Enumeration*

An error code for a managed asset pack.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```occ
enum BAManagedErrorCode : NSInteger;
```

## Topics

### Errors

- [`BAManagedErrorCodeAssetPackNotFound`](bamanagederrorcode/bamanagederrorcodeassetpacknotfound.md) — An error code that indicates the system couldn’t find an asset pack with the given identifier.
- [`BAManagedErrorCodeFileNotFound`](bamanagederrorcode/bamanagederrorcodefilenotfound.md) — An error code that indicates the system couldn’t find a file at the specified path.

### Enumeration Cases

- [`BAManagedErrorCodeLocalAvailabilityFailure`](bamanagederrorcode/bamanagederrorcodelocalavailabilityfailure.md) — An error code that indicates that the system couldn’t ensure the local availability of some or all of the requested asset packs.

## See Also

### Errors

- [`BAAssetPackIdentifierErrorKey`](baassetpackidentifiererrorkey.md) — The `-[NSError userInfo]` key for an asset pack’s identifier.
- [`BAManagedErrorDomain`](bamanagederrordomain.md) — The error domain for managed asset packs.
- [`BAErrorDomain`](baerrordomain.md)
- [`BAErrorCode`](baerrorcode.md)
