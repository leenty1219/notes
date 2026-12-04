---
title: "obsolete"
path: /documentation/backgroundassets/assetpack/status/obsolete
url: https://developer.apple.com/documentation/backgroundassets/assetpack/status/obsolete
kind: property
module: Background Assets
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# obsolete

*Type Property*

A status value that indicates that the asset pack is no longer available to download.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
static let obsolete: AssetPack.Status
```

## Discussion

Obsolete asset packs can’t be updated, and they also can’t be redownloaded once removed.

## See Also

### Updating assets

- [`upToDate`](uptodate.md) — A status value that indicates that the downloaded asset pack is up to date.
- [`outOfDate`](outofdate.md) — A status value that indicates that the downloaded asset pack is out of date.
- [`updateAvailable`](updateavailable.md) — A status value that indicates that an update to the asset pack is available to download.
