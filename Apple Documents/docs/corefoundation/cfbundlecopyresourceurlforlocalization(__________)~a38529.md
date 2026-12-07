---
title: "CFBundleCopyResourceURLForLocalization(_:_:_:_:_:)"
path: /documentation/corefoundation/cfbundlecopyresourceurlforlocalization(_:_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfbundlecopyresourceurlforlocalization(_:_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBundleCopyResourceURLForLocalization(_:_:_:_:_:)

*Function*

Returns the location of a localized resource in a bundle.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBundleCopyResourceURLForLocalization(_ bundle: CFBundle!, _ resourceName: CFString!, _ resourceType: CFString!, _ subDirName: CFString!, _ localizationName: CFString!) -> CFURL!
```

## Parameters

- `bundle`: The bundle to examine.
- `resourceName`: The name of the requested resource.
- `resourceType`: The abstract type of the resource to locate. The type is expressed as a filename extension, such as `jpg`.
- `subDirName`: The name of the subdirectory of the bundle’s resources directory to search. Pass `NULL` to search the standard CFBundle resource locations.
- `localizationName`: The name of the localization. This value should correspond to the name of one of the bundle’s language-specific resource directories without the `.lproj` extension. (This parameter is treated literally: If you pass `"de"`, the function will not match resources in a `German.lproj` directory in the bundle.)

## Return Value

The location of a localized resource in `bundle`, or `NULL` if the resource could not be found. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

Note that file names are case-sensitive, even on file systems (such as HFS+) that are not case sensitive with regards to file names.

You should typically have little reason to use this function (see Getting the Current Language and Locale)—CFBundle’s interfaces automatically apply the user’s preferences to determine which localized resource files to return in response to a programmatic request. See also [`CFBundleCopyBundleLocalizations(_:)`](cfbundlecopybundlelocalizations(__)~514240.md) for how to determine what localizations are available

## See Also

### Locating Bundle Resources

- [`CFBundleCloseBundleResourceMap(_:_:)`](cfbundleclosebundleresourcemap(____)~8cf730.md) — Closes an open resource map for a bundle. *(deprecated)*
- [`CFBundleCopyResourceURL(_:_:_:_:)`](cfbundlecopyresourceurl(________)~ec1bc7.md) — Returns the location of a resource contained in the specified bundle.
- [`CFBundleCopyResourceURLInDirectory(_:_:_:_:)`](cfbundlecopyresourceurlindirectory(________)~b69bd7.md) — Returns the location of a resource contained in the specified bundle directory without requiring the creation of a CFBundle object.
- [`CFBundleCopyResourceURLsOfType(_:_:_:)`](cfbundlecopyresourceurlsoftype(______)~064413.md) — Assembles an array of URLs specifying all of the resources of the specified type found in a bundle.
- [`CFBundleCopyResourceURLsOfTypeInDirectory(_:_:_:)`](cfbundlecopyresourceurlsoftypeindirectory(______)~7c6db3.md) — Returns an array of CFURL objects describing the locations of all resources in a bundle of the specified type without needing to create a CFBundle object.
- [`CFBundleCopyResourceURLsOfTypeForLocalization(_:_:_:_:)`](cfbundlecopyresourceurlsoftypeforlocalization(________)~4e542c.md) — Returns an array containing copies of the URL locations for a specified bundle, resource, and localization name.
- [`CFBundleOpenBundleResourceFiles(_:_:_:)`](cfbundleopenbundleresourcefiles(______)~a92400.md) — Opens the non-localized and localized resource files (if any) for a bundle in separate resource maps. *(deprecated)*
- [`CFBundleOpenBundleResourceMap(_:)`](cfbundleopenbundleresourcemap(__)~4513eb.md) — Opens the non-localized and localized resource files (if any) for a bundle in a single resource map. *(deprecated)*
