---
title: "CFBundleCopyResourceURLInDirectory(_:_:_:_:)"
path: /documentation/corefoundation/cfbundlecopyresourceurlindirectory(_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfbundlecopyresourceurlindirectory(_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBundleCopyResourceURLInDirectory(_:_:_:_:)

*Function*

Returns the location of a resource contained in the specified bundle directory without requiring the creation of a CFBundle object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBundleCopyResourceURLInDirectory(_ bundleURL: CFURL!, _ resourceName: CFString!, _ resourceType: CFString!, _ subDirName: CFString!) -> CFURL!
```

## Parameters

- `bundleURL`: The bundle to examine.
- `resourceName`: The name of the requested resource.
- `resourceType`: The abstract type of the requested resource. The type is expressed as a filename extension, such as `jpg`. Pass `NULL` if you don’t need to search by type.
- `subDirName`: The name of the subdirectory of the bundle’s resources directory  to search. Pass `NULL` to search the standard CFBundle resource locations.

## Return Value

A CFURL object describing the location of the requested resource, or `NULL` if the resource cannot be found. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

This function provides a means to obtain package information for a bundle without first creating a bundle. However, since CFBundle objects cache search results, it is faster to create a CFBundle object if you need to repeatedly access resources.

Note that searches are case-sensitive, even on file systems (such as HFS+) that are not case sensitive with regards to file names.

## See Also

### Locating Bundle Resources

- [`CFBundleCloseBundleResourceMap(_:_:)`](cfbundleclosebundleresourcemap(____)~8cf730.md) — Closes an open resource map for a bundle. *(deprecated)*
- [`CFBundleCopyResourceURL(_:_:_:_:)`](cfbundlecopyresourceurl(________)~ec1bc7.md) — Returns the location of a resource contained in the specified bundle.
- [`CFBundleCopyResourceURLsOfType(_:_:_:)`](cfbundlecopyresourceurlsoftype(______)~064413.md) — Assembles an array of URLs specifying all of the resources of the specified type found in a bundle.
- [`CFBundleCopyResourceURLsOfTypeInDirectory(_:_:_:)`](cfbundlecopyresourceurlsoftypeindirectory(______)~7c6db3.md) — Returns an array of CFURL objects describing the locations of all resources in a bundle of the specified type without needing to create a CFBundle object.
- [`CFBundleCopyResourceURLForLocalization(_:_:_:_:_:)`](cfbundlecopyresourceurlforlocalization(__________)~a38529.md) — Returns the location of a localized resource in a bundle.
- [`CFBundleCopyResourceURLsOfTypeForLocalization(_:_:_:_:)`](cfbundlecopyresourceurlsoftypeforlocalization(________)~4e542c.md) — Returns an array containing copies of the URL locations for a specified bundle, resource, and localization name.
- [`CFBundleOpenBundleResourceFiles(_:_:_:)`](cfbundleopenbundleresourcefiles(______)~a92400.md) — Opens the non-localized and localized resource files (if any) for a bundle in separate resource maps. *(deprecated)*
- [`CFBundleOpenBundleResourceMap(_:)`](cfbundleopenbundleresourcemap(__)~4513eb.md) — Opens the non-localized and localized resource files (if any) for a bundle in a single resource map. *(deprecated)*
