---
title: "failures"
path: /documentation/backgroundassets/assetpackmanager/localavailabilityerror/failures
url: https://developer.apple.com/documentation/backgroundassets/assetpackmanager/localavailabilityerror/failures
kind: property
module: Background Assets
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# failures

*Instance Property*

A dictionary that maps asset packs to errors describing why the system couldn’t ensure their local availability.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
let failures: [AssetPack : any Error]
```

## Mentioned in

- [Reducing download and storage demands with localized asset packs](../../reducing-download-and-storage-demands-with-localized-asset-packs.md)

## See Also

### Accessing availability status

- [`successes`](successes.md) — A set of asset packs for which the system successfully ensured local availability.
