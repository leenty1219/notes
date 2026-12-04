---
title: "CFBundleGetValueForInfoDictionaryKey(_:_:)"
path: /documentation/corefoundation/cfbundlegetvalueforinfodictionarykey(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfbundlegetvalueforinfodictionarykey(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBundleGetValueForInfoDictionaryKey(_:_:)

*Function*

Returns a value (localized if possible) from a bundle’s information dictionary.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBundleGetValueForInfoDictionaryKey(_ bundle: CFBundle!, _ key: CFString!) -> CFTypeRef!
```

## Parameters

- `bundle`: The bundle to examine.
- `key`: The key for the value to return.

## Return Value

A value corresponding to `key` in `bundle`’s information dictionary. If available, a localized value is returned, otherwise the global value is returned. Ownership follows the [The Get Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-SW1).

## Discussion

You should use this function rather than retrieving values directly from the info dictionary (`Info.plist`) because `CFBundleGetValueForInfoDictionaryKey` returns localized values if any are available (from the `InfoPlist.strings` file for the current locale).

## See Also

### Getting Bundle Properties

- [`CFBundleCopyBundleURL(_:)`](cfbundlecopybundleurl(__)~c6f499.md) — Returns the location of a bundle.
- [`CFBundleGetDevelopmentRegion(_:)`](cfbundlegetdevelopmentregion(__)~478976.md) — Returns the bundle’s development region from the bundle’s information property list.
- [`CFBundleGetIdentifier(_:)`](cfbundlegetidentifier(__)~5e8e08.md) — Returns the bundle identifier from a bundle’s information property list.
- [`CFBundleGetInfoDictionary(_:)`](cfbundlegetinfodictionary(__)~640c97.md) — Returns a bundle’s information dictionary.
- [`CFBundleGetLocalInfoDictionary(_:)`](cfbundlegetlocalinfodictionary(__)~6c8d8b.md) — Returns a bundle’s localized information dictionary.
- [`CFBundleCopyInfoDictionaryInDirectory(_:)`](cfbundlecopyinfodictionaryindirectory(__)~b279ea.md) — Returns a bundle’s information dictionary.
- [`CFBundleCopyInfoDictionaryForURL(_:)`](cfbundlecopyinfodictionaryforurl(__)~756151.md) — Returns the information dictionary for a given URL location.
- [`CFBundleGetPackageInfo(_:_:_:)`](cfbundlegetpackageinfo(______)~e27ced.md) — Returns a bundle’s package type and creator.
- [`CFBundleGetPackageInfoInDirectory(_:_:_:)`](cfbundlegetpackageinfoindirectory(______)~2b46f9.md) — Returns a bundle’s package type and creator without having to create a CFBundle object.
- [`CFBundleCopyExecutableArchitectures(_:)`](cfbundlecopyexecutablearchitectures(__)~2d7eb8.md) — Returns an array of CFNumbers representing the architectures a given bundle provides.
- [`CFBundleCopyExecutableArchitecturesForURL(_:)`](cfbundlecopyexecutablearchitecturesforurl(__)~e303a6.md) — Returns an array of CFNumbers representing the architectures a given URL provides.
- [`CFBundleGetVersionNumber(_:)`](cfbundlegetversionnumber(__)~afc945.md) — Returns a bundle’s version number.
