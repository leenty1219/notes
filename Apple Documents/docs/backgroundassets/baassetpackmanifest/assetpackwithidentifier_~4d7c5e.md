---
title: "assetPackWithIdentifier:"
path: /documentation/backgroundassets/baassetpackmanifest/assetpackwithidentifier:
url: https://developer.apple.com/documentation/backgroundassets/baassetpackmanifest/assetpackwithidentifier:
kind: method
module: Background Assets
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# assetPackWithIdentifier:

*Instance Method*

Returns the asset pack in this manifest with the given identifier.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```occ
- (BAAssetPack *) assetPackWithIdentifier:(NSString *) assetPackIdentifier;
```

## Parameters

- `assetPackIdentifier`: The asset pack’s identifier.

## Return Value

The asset pack, if it could be found in this manifest; otherwise, `nil`.

## See Also

### Getting asset packs

- [`assetPacks`](assetpacks.md) — The asset packs in this manifest that are available to download.
