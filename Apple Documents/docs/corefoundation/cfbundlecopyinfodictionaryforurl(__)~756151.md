---
title: "CFBundleCopyInfoDictionaryForURL(_:)"
path: /documentation/corefoundation/cfbundlecopyinfodictionaryforurl(_:)
url: https://developer.apple.com/documentation/corefoundation/cfbundlecopyinfodictionaryforurl(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBundleCopyInfoDictionaryForURL(_:)

*Function*

Returns the information dictionary for a given URL location.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBundleCopyInfoDictionaryForURL(_ url: CFURL!) -> CFDictionary!
```

## Parameters

- `url`: A CFURL object describing the location of a file.

## Return Value

A CFDictionary object containing `url`’s information dictionary. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

For a directory URL, this is equivalent to [`CFBundleCopyInfoDictionaryInDirectory(_:)`](cfbundlecopyinfodictionaryindirectory(__)~b279ea.md). For a plain file URL representing an unbundled application, this function will attempt to read an information dictionary either from the `(__TEXT, __info_plist)` section of the file (for a Mach-O file) or from a `plst` resource.

## See Also

### Getting Bundle Properties

- [`CFBundleCopyBundleURL(_:)`](cfbundlecopybundleurl(__)~c6f499.md) — Returns the location of a bundle.
- [`CFBundleGetDevelopmentRegion(_:)`](cfbundlegetdevelopmentregion(__)~478976.md) — Returns the bundle’s development region from the bundle’s information property list.
- [`CFBundleGetIdentifier(_:)`](cfbundlegetidentifier(__)~5e8e08.md) — Returns the bundle identifier from a bundle’s information property list.
- [`CFBundleGetInfoDictionary(_:)`](cfbundlegetinfodictionary(__)~640c97.md) — Returns a bundle’s information dictionary.
- [`CFBundleGetLocalInfoDictionary(_:)`](cfbundlegetlocalinfodictionary(__)~6c8d8b.md) — Returns a bundle’s localized information dictionary.
- [`CFBundleGetValueForInfoDictionaryKey(_:_:)`](cfbundlegetvalueforinfodictionarykey(____)~7b6152.md) — Returns a value (localized if possible) from a bundle’s information dictionary.
- [`CFBundleCopyInfoDictionaryInDirectory(_:)`](cfbundlecopyinfodictionaryindirectory(__)~b279ea.md) — Returns a bundle’s information dictionary.
- [`CFBundleGetPackageInfo(_:_:_:)`](cfbundlegetpackageinfo(______)~e27ced.md) — Returns a bundle’s package type and creator.
- [`CFBundleGetPackageInfoInDirectory(_:_:_:)`](cfbundlegetpackageinfoindirectory(______)~2b46f9.md) — Returns a bundle’s package type and creator without having to create a CFBundle object.
- [`CFBundleCopyExecutableArchitectures(_:)`](cfbundlecopyexecutablearchitectures(__)~2d7eb8.md) — Returns an array of CFNumbers representing the architectures a given bundle provides.
- [`CFBundleCopyExecutableArchitecturesForURL(_:)`](cfbundlecopyexecutablearchitecturesforurl(__)~e303a6.md) — Returns an array of CFNumbers representing the architectures a given URL provides.
- [`CFBundleGetVersionNumber(_:)`](cfbundlegetversionnumber(__)~afc945.md) — Returns a bundle’s version number.
