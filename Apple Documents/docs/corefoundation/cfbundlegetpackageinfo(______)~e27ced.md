---
title: "CFBundleGetPackageInfo(_:_:_:)"
path: /documentation/corefoundation/cfbundlegetpackageinfo(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfbundlegetpackageinfo(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBundleGetPackageInfo(_:_:_:)

*Function*

Returns a bundle’s package type and creator.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBundleGetPackageInfo(_ bundle: CFBundle!, _ packageType: UnsafeMutablePointer<UInt32>!, _ packageCreator: UnsafeMutablePointer<UInt32>!)
```

## Parameters

- `bundle`: The bundle to examine.
- `packageType`: On return, the four-letter type code for the bundle. This is `APPL` for applications, `FMWK` for frameworks, and `BNDL` for generic bundles. Or a more specific type code for generic bundles.
- `packageCreator`: On return, the four-letter “creator” code for the bundle.

## See Also

### Getting Bundle Properties

- [`CFBundleCopyBundleURL(_:)`](cfbundlecopybundleurl(__)~c6f499.md) — Returns the location of a bundle.
- [`CFBundleGetDevelopmentRegion(_:)`](cfbundlegetdevelopmentregion(__)~478976.md) — Returns the bundle’s development region from the bundle’s information property list.
- [`CFBundleGetIdentifier(_:)`](cfbundlegetidentifier(__)~5e8e08.md) — Returns the bundle identifier from a bundle’s information property list.
- [`CFBundleGetInfoDictionary(_:)`](cfbundlegetinfodictionary(__)~640c97.md) — Returns a bundle’s information dictionary.
- [`CFBundleGetLocalInfoDictionary(_:)`](cfbundlegetlocalinfodictionary(__)~6c8d8b.md) — Returns a bundle’s localized information dictionary.
- [`CFBundleGetValueForInfoDictionaryKey(_:_:)`](cfbundlegetvalueforinfodictionarykey(____)~7b6152.md) — Returns a value (localized if possible) from a bundle’s information dictionary.
- [`CFBundleCopyInfoDictionaryInDirectory(_:)`](cfbundlecopyinfodictionaryindirectory(__)~b279ea.md) — Returns a bundle’s information dictionary.
- [`CFBundleCopyInfoDictionaryForURL(_:)`](cfbundlecopyinfodictionaryforurl(__)~756151.md) — Returns the information dictionary for a given URL location.
- [`CFBundleGetPackageInfoInDirectory(_:_:_:)`](cfbundlegetpackageinfoindirectory(______)~2b46f9.md) — Returns a bundle’s package type and creator without having to create a CFBundle object.
- [`CFBundleCopyExecutableArchitectures(_:)`](cfbundlecopyexecutablearchitectures(__)~2d7eb8.md) — Returns an array of CFNumbers representing the architectures a given bundle provides.
- [`CFBundleCopyExecutableArchitecturesForURL(_:)`](cfbundlecopyexecutablearchitecturesforurl(__)~e303a6.md) — Returns an array of CFNumbers representing the architectures a given URL provides.
- [`CFBundleGetVersionNumber(_:)`](cfbundlegetversionnumber(__)~afc945.md) — Returns a bundle’s version number.
