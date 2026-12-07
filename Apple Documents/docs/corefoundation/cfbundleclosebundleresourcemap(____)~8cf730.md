---
title: "CFBundleCloseBundleResourceMap(_:_:)"
path: /documentation/corefoundation/cfbundleclosebundleresourcemap(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfbundleclosebundleresourcemap(_:_:)
kind: func
module: Core Foundation
platforms: "macOS 10.0+ (deprecated 10.15)"
---

# CFBundleCloseBundleResourceMap(_:_:)

*Function*

Closes an open resource map for a bundle.

**Availability:** macOS 10.0+ (deprecated 10.15)

```swift
func CFBundleCloseBundleResourceMap(_ bundle: CFBundle!, _ refNum: CFBundleRefNum)
```

## Parameters

- `bundle`: The bundle whose resource map is referenced by `refNum`.
- `refNum`: The reference number for a resource map to close.

## Discussion

You open a resource map using either [`CFBundleOpenBundleResourceFiles(_:_:_:)`](cfbundleopenbundleresourcefiles(______)~a92400.md) or [`CFBundleOpenBundleResourceMap(_:)`](cfbundleopenbundleresourcemap(__)~4513eb.md).

## See Also

### Locating Bundle Resources

- [`CFBundleCopyResourceURL(_:_:_:_:)`](cfbundlecopyresourceurl(________)~ec1bc7.md) — Returns the location of a resource contained in the specified bundle.
- [`CFBundleCopyResourceURLInDirectory(_:_:_:_:)`](cfbundlecopyresourceurlindirectory(________)~b69bd7.md) — Returns the location of a resource contained in the specified bundle directory without requiring the creation of a CFBundle object.
- [`CFBundleCopyResourceURLsOfType(_:_:_:)`](cfbundlecopyresourceurlsoftype(______)~064413.md) — Assembles an array of URLs specifying all of the resources of the specified type found in a bundle.
- [`CFBundleCopyResourceURLsOfTypeInDirectory(_:_:_:)`](cfbundlecopyresourceurlsoftypeindirectory(______)~7c6db3.md) — Returns an array of CFURL objects describing the locations of all resources in a bundle of the specified type without needing to create a CFBundle object.
- [`CFBundleCopyResourceURLForLocalization(_:_:_:_:_:)`](cfbundlecopyresourceurlforlocalization(__________)~a38529.md) — Returns the location of a localized resource in a bundle.
- [`CFBundleCopyResourceURLsOfTypeForLocalization(_:_:_:_:)`](cfbundlecopyresourceurlsoftypeforlocalization(________)~4e542c.md) — Returns an array containing copies of the URL locations for a specified bundle, resource, and localization name.
- [`CFBundleOpenBundleResourceFiles(_:_:_:)`](cfbundleopenbundleresourcefiles(______)~a92400.md) — Opens the non-localized and localized resource files (if any) for a bundle in separate resource maps. *(deprecated)*
- [`CFBundleOpenBundleResourceMap(_:)`](cfbundleopenbundleresourcemap(__)~4513eb.md) — Opens the non-localized and localized resource files (if any) for a bundle in a single resource map. *(deprecated)*
