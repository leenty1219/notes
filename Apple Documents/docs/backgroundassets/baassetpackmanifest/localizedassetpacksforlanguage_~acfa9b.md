---
title: "localizedAssetPacksForLanguage:"
path: /documentation/backgroundassets/baassetpackmanifest/localizedassetpacksforlanguage:
url: https://developer.apple.com/documentation/backgroundassets/baassetpackmanifest/localizedassetpacksforlanguage:
kind: method
module: Background Assets
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# localizedAssetPacksForLanguage:

*Instance Method*

Returns the subset of asset packs in this manifest that are available to download and that best match the specified language.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```occ
- (NSSet<BAAssetPack *> *) localizedAssetPacksForLanguage:(NSString *) languageIdentifier;
```

## Parameters

- `languageIdentifier`: The language’s BCP-47 identifier.

## Return Value

The localized asset packs.

## Discussion

Depending on which languages are available, the returned asset packs’ respective languages may not exactly match the specified language.

## See Also

### Getting localized asset packs

- [`localizedAssetPacks`](localizedassetpacks.md) — The subset of asset packs in this manifest that best match the current preferred languages.
