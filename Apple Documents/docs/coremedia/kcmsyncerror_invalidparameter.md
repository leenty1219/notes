---
title: "kCMSyncError_InvalidParameter"
path: /documentation/coremedia/kcmsyncerror_invalidparameter
url: https://developer.apple.com/documentation/coremedia/kcmsyncerror_invalidparameter
kind: var
module: Core Media
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# kCMSyncError_InvalidParameter

*Global Variable*

A sync error that indicates a parameter isn’t valid.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var kCMSyncError_InvalidParameter: OSStatus { get }
```

## Discussion

Indicates `NULL` or zero was passed for a required parameter.

## See Also

### Constants

- [`kCMSyncError_MissingRequiredParameter`](kcmsyncerror_missingrequiredparameter.md) — A sync error that indicates a parameter is missing.
- [`kCMSyncError_AllocationFailed`](kcmsyncerror_allocationfailed.md) — A sync error that indicates the memory allocation fails.
- [`kCMSyncError_RateMustBeNonZero`](kcmsyncerror_ratemustbenonzero.md) — A sync error that indicates the rate is nonzero.
