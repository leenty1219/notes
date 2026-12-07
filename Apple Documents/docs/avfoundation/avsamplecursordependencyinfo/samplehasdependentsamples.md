---
title: "sampleHasDependentSamples"
path: /documentation/avfoundation/avsamplecursordependencyinfo/samplehasdependentsamples
url: https://developer.apple.com/documentation/avfoundation/avsamplecursordependencyinfo/samplehasdependentsamples
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# sampleHasDependentSamples

*Instance Property*

A Boolean value that determines whether the sample has dependent samples.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var sampleHasDependentSamples: ObjCBool
```

## Discussion

This value indicates the sample has dependent samples when [`sampleIndicatesWhetherItHasDependentSamples`](sampleindicateswhetherithasdependentsamples.md) is [`true`](../../swift/true.md).

## See Also

### Dependency information

- [`sampleIndicatesWhetherItHasDependentSamples`](sampleindicateswhetherithasdependentsamples.md) — A Boolean value that determines whether the sample indicates if other samples depend on it.
- [`sampleIndicatesWhetherItDependsOnOthers`](sampleindicateswhetheritdependsonothers.md) — A Boolean value that determines whether the sample indicates that it depends on other samples.
- [`sampleDependsOnOthers`](sampledependsonothers.md) — A Boolean value that determines whether the sample depends on other samples.
- [`sampleIndicatesWhetherItHasRedundantCoding`](sampleindicateswhetherithasredundantcoding.md) — A Boolean value that determines whether the sample indicates that it has redundant coding.
- [`sampleHasRedundantCoding`](samplehasredundantcoding.md) — A Boolean value that determines whether the sample has redundant coding.
