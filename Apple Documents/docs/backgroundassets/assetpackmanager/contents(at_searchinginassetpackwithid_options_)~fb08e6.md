---
title: "contents(at:searchingInAssetPackWithID:options:)"
path: /documentation/backgroundassets/assetpackmanager/contents(at:searchinginassetpackwithid:options:)
url: https://developer.apple.com/documentation/backgroundassets/assetpackmanager/contents(at:searchinginassetpackwithid:options:)
kind: method
module: Background Assets
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# contents(at:searchingInAssetPackWithID:options:)

*Instance Method*

Returns the contents of an asset file at the specified relative path.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
nonisolated func contents(at path: FilePath, searchingInAssetPackWithID assetPackID: String? = nil, options: Data.ReadingOptions = .mappedIfSafe) throws -> Data
```

## Parameters

- `path`: The relative path.
- `assetPackID`: The ID of the asset pack in which to search for the file. By default, all downloaded asset packs are searched.
- `options`: Options for how to read the file’s contents into a `Data` instance.

## Return Value

The file’s contents.

## Mentioned in

- [Downloading Apple-hosted asset packs](../downloading-apple-hosted-asset-packs.md)

## Discussion

All asset packs share the same namespace, so you can treat the overall collection of downloaded asset packs as if it were a single root directory that contains all of your subdirectories and asset files, regardless of the specific asset pack in which any particular file resides. If there’s a file-path collision across multiple asset packs, then it’s undefined from which asset pack the file will be read unless you explicitly limit the search to a particular asset pack by passing a non-`nil` ID to the `assetPackID` parameter.

> **Throws**
>
> [`ManagedBackgroundAssetsError.fileNotFound(at:)`](../managedbackgroundassetserror/filenotfound(at_)~89c0ba.md) when no file is found at `path`.

> **Throws**
>
> When the path is not relative or when some other error occurs while finding or reading the requested file.

## See Also

### Accessing asset contents

- [`contents(at:asLocalizedFor:options:)`](contents(at_aslocalizedfor_options_)~566dd7.md) — Returns the contents of a localized asset file at the specified relative path.
- [`descriptor(for:searchingInAssetPackWithID:)`](descriptor(for_searchinginassetpackwithid_)~7881b7.md) — Opens and returns a file descriptor for an asset file at the specified relative path.
- [`descriptor(for:asLocalizedFor:)`](descriptor(for_aslocalizedfor_)~f2cbaf.md) — Opens and returns a file descriptor for a localized asset file at the specified relative path.
- [`url(for:)`](url(for_)~e19d47.md) — Returns a URL for the specified relative path.
- [`url(for:asLocalizedFor:)`](url(for_aslocalizedfor_)~761a9e.md) — Returns a URL for the specified relative path.
