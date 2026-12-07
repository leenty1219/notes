---
title: "CFBundleCopyAuxiliaryExecutableURL(_:_:)"
path: /documentation/corefoundation/cfbundlecopyauxiliaryexecutableurl(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfbundlecopyauxiliaryexecutableurl(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBundleCopyAuxiliaryExecutableURL(_:_:)

*Function*

Returns the location of a bundle’s auxiliary executable code.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBundleCopyAuxiliaryExecutableURL(_ bundle: CFBundle!, _ executableName: CFString!) -> CFURL!
```

## Parameters

- `bundle`: The bundle to examine.
- `executableName`: The name of `bundle`’s auxiliary executable code.

## Return Value

The URL location of the specified bundle’s auxiliary executable code, or `NULL` if it could not be found. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

This function can be used to find executables other than your main executable. This is useful, for instance, for applications that have some command line tool that is packaged with and used by the application. The tool can be packaged in the various platform executable directories in the bundle and can be located with this function. This allows an application to ship versions of the tool for each platform as it does for the main application executable.

## See Also

### Finding Locations in a Bundle

- [`CFBundleCopyBuiltInPlugInsURL(_:)`](cfbundlecopybuiltinpluginsurl(__)~cb07bf.md) — Returns the location of a bundle’s built in plug-in.
- [`CFBundleCopyExecutableURL(_:)`](cfbundlecopyexecutableurl(__)~df1604.md) — Returns the location of a bundle’s main executable code.
- [`CFBundleCopyPrivateFrameworksURL(_:)`](cfbundlecopyprivateframeworksurl(__)~b6fb6d.md) — Returns the location of a bundle’s private Frameworks directory.
- [`CFBundleCopyResourcesDirectoryURL(_:)`](cfbundlecopyresourcesdirectoryurl(__)~832806.md) — Returns the location of a bundle’s Resources directory.
- [`CFBundleCopySharedFrameworksURL(_:)`](cfbundlecopysharedframeworksurl(__)~1e55df.md) — Returns the location of a bundle’s shared frameworks directory.
- [`CFBundleCopySharedSupportURL(_:)`](cfbundlecopysharedsupporturl(__)~4d4f68.md) — Returns the location of a bundle’s shared support files directory.
- [`CFBundleCopySupportFilesDirectoryURL(_:)`](cfbundlecopysupportfilesdirectoryurl(__)~b14ba7.md) — Returns the location of the bundle’s support files directory.
