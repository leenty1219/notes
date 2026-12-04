---
title: "init(contentsOf:appGroupID:)"
path: /documentation/backgroundassets/assetpackmanifest/init(contentsof:appgroupid:)
url: https://developer.apple.com/documentation/backgroundassets/assetpackmanifest/init(contentsof:appgroupid:)
kind: init
module: Background Assets
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# init(contentsOf:appGroupID:)

*Initializer*

Creates a manifest in memory given a URL to the manifest’s representation as a JSON file on disk.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
init(contentsOf url: URL, appGroupID: String) throws
```

## Parameters

- `url`: A URL to a local JSON file.
- `appGroupID`: The ID of the app group in which to store unmanaged asset packs that are downloaded from this manifest.

## See Also

### Creating an asset pack manifest

- [`init(from:appGroupID:)`](init(from_appgroupid_)~020109.md) — Creates a manifest in memory given JSON-encoded data.
