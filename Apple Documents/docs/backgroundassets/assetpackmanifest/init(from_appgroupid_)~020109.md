---
title: "init(from:appGroupID:)"
path: /documentation/backgroundassets/assetpackmanifest/init(from:appgroupid:)
url: https://developer.apple.com/documentation/backgroundassets/assetpackmanifest/init(from:appgroupid:)
kind: init
module: Background Assets
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# init(from:appGroupID:)

*Initializer*

Creates a manifest in memory given JSON-encoded data.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
init(from data: Data, appGroupID: String) throws
```

## Parameters

- `data`: JSON-encoded data.
- `appGroupID`: The ID of the app group in which to store unmanaged asset packs that are downloaded from this manifest.

## See Also

### Creating an asset pack manifest

- [`init(contentsOf:appGroupID:)`](init(contentsof_appgroupid_)~fcab00.md) — Creates a manifest in memory given a URL to the manifest’s representation as a JSON file on disk.
