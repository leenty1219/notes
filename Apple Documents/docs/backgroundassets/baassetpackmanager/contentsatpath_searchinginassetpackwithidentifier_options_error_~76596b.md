---
title: "contentsAtPath:searchingInAssetPackWithIdentifier:options:error:"
path: /documentation/backgroundassets/baassetpackmanager/contentsatpath:searchinginassetpackwithidentifier:options:error:
url: https://developer.apple.com/documentation/backgroundassets/baassetpackmanager/contentsatpath:searchinginassetpackwithidentifier:options:error:
kind: method
module: Background Assets
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# contentsAtPath:searchingInAssetPackWithIdentifier:options:error:

*Instance Method*

Returns the contents of an asset file at the specified relative path.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```occ
- (NSData *) contentsAtPath:(NSString *) path searchingInAssetPackWithIdentifier:(NSString *) assetPackIdentifier options:(NSDataReadingOptions) options error:(NSError **) error;
```

## Parameters

- `path`: The relative file path.
- `assetPackIdentifier`: The identifier of the asset pack in which you want to search for the file or `nil` if you want to search in all asset packs.
- `options`: Options for how to read the file’s contents into a data object.
- `error`: A pointer to an error that will be set if an error occurs. If no file is found at `path`, then `error` will point to an `NSError` object with [`BAManagedErrorCodeFileNotFound`](../bamanagederrorcode/bamanagederrorcodefilenotfound.md) as its code.

## Return Value

The file’s contents or `nil` if an error occurred.

## Discussion

All asset packs share the same namespace, so you can treat the overall collection of downloaded asset packs as if it were a single root directory that contains all of your subdirectories and asset files, regardless of the specific asset pack in which any particular file resides. If there’s a file-path collision across multiple asset packs, then it’s undefined from which asset pack the file will be read unless you explicitly limit the search to a particular asset pack by passing a non-`nil` identifier to the `assetPackIdentifier` parameter.

## See Also

### Accessing asset contents

- [`contentsAtPath:asLocalizedForLanguage:options:error:`](contentsatpath_aslocalizedforlanguage_options_error_~9344f7.md) — Returns the contents of a localized asset file at the specified relative path.
- [`fileDescriptorForPath:searchingInAssetPackWithIdentifier:error:`](filedescriptorforpath_searchinginassetpackwithidentifier_error_~429c3c.md) — Opens and returns a file descriptor for the asset file at the specified relative path.
- [`fileDescriptorForPath:asLocalizedForLanguage:error:`](filedescriptorforpath_aslocalizedforlanguage_error_~594a41.md) — Opens and returns a file descriptor for a localized asset file at the specified relative path.
- [`URLForPath:error:`](urlforpath_error_~c5c801.md) — Returns a URL for the specified relative path.
- [`URLForPath:asLocalizedForLanguage:error:`](urlforpath_aslocalizedforlanguage_error_~83bf59.md) — Returns a URL for the specified relative path.
