---
title: "descriptor(for:searchingInAssetPackWithID:)"
path: /documentation/backgroundassets/assetpackmanager/descriptor(for:searchinginassetpackwithid:)
url: https://developer.apple.com/documentation/backgroundassets/assetpackmanager/descriptor(for:searchinginassetpackwithid:)
kind: method
module: Background Assets
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# descriptor(for:searchingInAssetPackWithID:)

*Instance Method*

Opens and returns a file descriptor for an asset file at the specified relative path.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
nonisolated func descriptor(for path: FilePath, searchingInAssetPackWithID assetPackID: String? = nil) throws -> FileDescriptor
```

## Parameters

- `path`: The relative path.
- `assetPackID`: The ID of the asset pack in which to search for the file. By default, all downloaded asset packs are searched.

## Return Value

A descriptor for the opened file.

## Mentioned in

- [Downloading Apple-hosted asset packs](../downloading-apple-hosted-asset-packs.md)

## Discussion

> **Important**
>
> It’s your responsibility to close the file descriptor when you’re done using it.

All asset packs share the same namespace, so you can treat the overall collection of downloaded asset packs as if it were a single root directory that contains all of your subdirectories and asset files, regardless of the specific asset pack in which any particular file resides. If there’s a path collision across multiple asset packs, then it’s undefined from which asset pack the file will be read unless you explicitly limit the search to a particular asset pack by passing a non-`nil` ID to the `assetPackID` parameter.

> **Throws**
>
> [`ManagedBackgroundAssetsError.fileNotFound(at:)`](../managedbackgroundassetserror/filenotfound(at_)~89c0ba.md) when no file is found at `path`.

> **Throws**
>
> When the path is not relative or when some other error occurs while finding or opening the requested file.

> **Remark**
>
> Use this method if you need low-level access to the file descriptor. If you don’t, then use [`contents(at:searchingInAssetPackWithID:options:)`](contents(at_searchinginassetpackwithid_options_)~fb08e6.md) instead.

## See Also

### Accessing asset contents

- [`contents(at:searchingInAssetPackWithID:options:)`](contents(at_searchinginassetpackwithid_options_)~fb08e6.md) — Returns the contents of an asset file at the specified relative path.
- [`contents(at:asLocalizedFor:options:)`](contents(at_aslocalizedfor_options_)~566dd7.md) — Returns the contents of a localized asset file at the specified relative path.
- [`descriptor(for:asLocalizedFor:)`](descriptor(for_aslocalizedfor_)~f2cbaf.md) — Opens and returns a file descriptor for a localized asset file at the specified relative path.
- [`url(for:)`](url(for_)~e19d47.md) — Returns a URL for the specified relative path.
- [`url(for:asLocalizedFor:)`](url(for_aslocalizedfor_)~761a9e.md) — Returns a URL for the specified relative path.
