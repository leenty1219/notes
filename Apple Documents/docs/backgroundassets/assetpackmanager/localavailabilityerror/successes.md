---
title: "successes"
path: /documentation/backgroundassets/assetpackmanager/localavailabilityerror/successes
url: https://developer.apple.com/documentation/backgroundassets/assetpackmanager/localavailabilityerror/successes
kind: property
module: Background Assets
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# successes

*Instance Property*

A set of asset packs for which the system successfully ensured local availability.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
let successes: Set<AssetPack>
```

## Mentioned in

- [Reducing download and storage demands with localized asset packs](../../reducing-download-and-storage-demands-with-localized-asset-packs.md)

## See Also

### Accessing availability status

- [`failures`](failures.md) — A dictionary that maps asset packs to errors describing why the system couldn’t ensure their local availability.
