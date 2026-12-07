---
title: "sampleHasRedundantCoding"
path: /documentation/avfoundation/avsamplecursordependencyinfo/samplehasredundantcoding
url: https://developer.apple.com/documentation/avfoundation/avsamplecursordependencyinfo/samplehasredundantcoding
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# sampleHasRedundantCoding

*Instance Property*

A Boolean value that determines whether the sample has redundant coding.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var sampleHasRedundantCoding: ObjCBool
```

## Discussion

This value indicates the sample has redundant coding when [`sampleIndicatesWhetherItHasRedundantCoding`](sampleindicateswhetherithasredundantcoding.md) is `true`.

## See Also

### Dependency information

- [`sampleIndicatesWhetherItHasDependentSamples`](sampleindicateswhetherithasdependentsamples.md) — A Boolean value that determines whether the sample indicates if other samples depend on it.
- [`sampleHasDependentSamples`](samplehasdependentsamples.md) — A Boolean value that determines whether the sample has dependent samples.
- [`sampleIndicatesWhetherItDependsOnOthers`](sampleindicateswhetheritdependsonothers.md) — A Boolean value that determines whether the sample indicates that it depends on other samples.
- [`sampleDependsOnOthers`](sampledependsonothers.md) — A Boolean value that determines whether the sample depends on other samples.
- [`sampleIndicatesWhetherItHasRedundantCoding`](sampleindicateswhetherithasredundantcoding.md) — A Boolean value that determines whether the sample indicates that it has redundant coding.
