---
title: "sampleDependsOnOthers"
path: /documentation/avfoundation/avsamplecursordependencyinfo/sampledependsonothers
url: https://developer.apple.com/documentation/avfoundation/avsamplecursordependencyinfo/sampledependsonothers
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# sampleDependsOnOthers

*Instance Property*

A Boolean value that determines whether the sample depends on other samples.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var sampleDependsOnOthers: ObjCBool
```

## Discussion

This value indicates whether the sample depends on other media samples when [`sampleIndicatesWhetherItDependsOnOthers`](sampleindicateswhetheritdependsonothers.md) is [`true`](../../swift/true.md).

## See Also

### Dependency information

- [`sampleIndicatesWhetherItHasDependentSamples`](sampleindicateswhetherithasdependentsamples.md) — A Boolean value that determines whether the sample indicates if other samples depend on it.
- [`sampleHasDependentSamples`](samplehasdependentsamples.md) — A Boolean value that determines whether the sample has dependent samples.
- [`sampleIndicatesWhetherItDependsOnOthers`](sampleindicateswhetheritdependsonothers.md) — A Boolean value that determines whether the sample indicates that it depends on other samples.
- [`sampleIndicatesWhetherItHasRedundantCoding`](sampleindicateswhetherithasredundantcoding.md) — A Boolean value that determines whether the sample indicates that it has redundant coding.
- [`sampleHasRedundantCoding`](samplehasredundantcoding.md) — A Boolean value that determines whether the sample has redundant coding.
