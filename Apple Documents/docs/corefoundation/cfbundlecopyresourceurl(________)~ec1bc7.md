---
title: "CFBundleCopyResourceURL(_:_:_:_:)"
path: /documentation/corefoundation/cfbundlecopyresourceurl(_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfbundlecopyresourceurl(_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBundleCopyResourceURL(_:_:_:_:)

*Function*

Returns the location of a resource contained in the specified bundle.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBundleCopyResourceURL(_ bundle: CFBundle!, _ resourceName: CFString!, _ resourceType: CFString!, _ subDirName: CFString!) -> CFURL!
```

## Parameters

- `bundle`: The bundle to examine.
- `resourceName`: The name of the requested resource.
- `resourceType`: The abstract type of the requested resource. The type is expressed as a filename extension, such as `jpg`. Pass `NULL` if `resourceName` is the complete name of the file you’re looking for, including any extension.
- `subDirName`: The name of the subdirectory of the bundle’s resources directory to search. Pass `NULL` to search the standard CFBundle resource locations.

## Return Value

A CFURL object describing the location of the requested resource, or `NULL` if the resource cannot be found. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

For example, if a bundle contains a subdirectory `WaterSounds` that includes a file `Water1.aiff`, you can retrieve the URL for the file using:

```objc
CFBundleCopyResourceURL(bundle, CFSTR("Water1"), CFSTR("aiff"), CFSTR("WaterSounds"));
```

## See Also

### Locating Bundle Resources

- [`CFBundleCloseBundleResourceMap(_:_:)`](cfbundleclosebundleresourcemap(____)~8cf730.md) — Closes an open resource map for a bundle. *(deprecated)*
- [`CFBundleCopyResourceURLInDirectory(_:_:_:_:)`](cfbundlecopyresourceurlindirectory(________)~b69bd7.md) — Returns the location of a resource contained in the specified bundle directory without requiring the creation of a CFBundle object.
- [`CFBundleCopyResourceURLsOfType(_:_:_:)`](cfbundlecopyresourceurlsoftype(______)~064413.md) — Assembles an array of URLs specifying all of the resources of the specified type found in a bundle.
- [`CFBundleCopyResourceURLsOfTypeInDirectory(_:_:_:)`](cfbundlecopyresourceurlsoftypeindirectory(______)~7c6db3.md) — Returns an array of CFURL objects describing the locations of all resources in a bundle of the specified type without needing to create a CFBundle object.
- [`CFBundleCopyResourceURLForLocalization(_:_:_:_:_:)`](cfbundlecopyresourceurlforlocalization(__________)~a38529.md) — Returns the location of a localized resource in a bundle.
- [`CFBundleCopyResourceURLsOfTypeForLocalization(_:_:_:_:)`](cfbundlecopyresourceurlsoftypeforlocalization(________)~4e542c.md) — Returns an array containing copies of the URL locations for a specified bundle, resource, and localization name.
- [`CFBundleOpenBundleResourceFiles(_:_:_:)`](cfbundleopenbundleresourcefiles(______)~a92400.md) — Opens the non-localized and localized resource files (if any) for a bundle in separate resource maps. *(deprecated)*
- [`CFBundleOpenBundleResourceMap(_:)`](cfbundleopenbundleresourcemap(__)~4513eb.md) — Opens the non-localized and localized resource files (if any) for a bundle in a single resource map. *(deprecated)*
