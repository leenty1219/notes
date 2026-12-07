---
title: "BAManagedErrorCodeLocalAvailabilityFailure"
path: /documentation/backgroundassets/bamanagederrorcode/bamanagederrorcodelocalavailabilityfailure
url: https://developer.apple.com/documentation/backgroundassets/bamanagederrorcode/bamanagederrorcodelocalavailabilityfailure
kind: case
module: Background Assets
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# BAManagedErrorCodeLocalAvailabilityFailure

*Enumeration Case*

An error code that indicates that the system couldn’t ensure the local availability of some or all of the requested asset packs.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```occ
BAManagedErrorCodeLocalAvailabilityFailure
```

## Discussion

Refer to the values in `-[NSError userInfo]` for the keys [`BASuccessesErrorKey`](../basuccesseserrorkey.md) and [`BAFailuresErrorKey`](../bafailureserrorkey.md) for, respectively, the asset packs the local availability of which the system ensured successfully and the asset packs the local availability of which the system couldn’t ensure with associated underlying errors for the latter.
