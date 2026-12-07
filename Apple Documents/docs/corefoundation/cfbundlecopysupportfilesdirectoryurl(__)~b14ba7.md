---
title: "CFBundleCopySupportFilesDirectoryURL(_:)"
path: /documentation/corefoundation/cfbundlecopysupportfilesdirectoryurl(_:)
url: https://developer.apple.com/documentation/corefoundation/cfbundlecopysupportfilesdirectoryurl(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBundleCopySupportFilesDirectoryURL(_:)

*Function*

Returns the location of the bundle’s support files directory.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBundleCopySupportFilesDirectoryURL(_ bundle: CFBundle!) -> CFURL!
```

## Parameters

- `bundle`: The CFBundle object whose support files directory you want to locate.

## Return Value

A CFURL object describing the location of the bundle’s support files directory, or `NULL` if it could not be found. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

In general, you should never need to use this function. Use [`CFBundleCopyResourceURL(_:_:_:_:)`](cfbundlecopyresourceurl(________)~ec1bc7.md) and similar functions instead.

## See Also

### Finding Locations in a Bundle

- [`CFBundleCopyAuxiliaryExecutableURL(_:_:)`](cfbundlecopyauxiliaryexecutableurl(____)~217097.md) — Returns the location of a bundle’s auxiliary executable code.
- [`CFBundleCopyBuiltInPlugInsURL(_:)`](cfbundlecopybuiltinpluginsurl(__)~cb07bf.md) — Returns the location of a bundle’s built in plug-in.
- [`CFBundleCopyExecutableURL(_:)`](cfbundlecopyexecutableurl(__)~df1604.md) — Returns the location of a bundle’s main executable code.
- [`CFBundleCopyPrivateFrameworksURL(_:)`](cfbundlecopyprivateframeworksurl(__)~b6fb6d.md) — Returns the location of a bundle’s private Frameworks directory.
- [`CFBundleCopyResourcesDirectoryURL(_:)`](cfbundlecopyresourcesdirectoryurl(__)~832806.md) — Returns the location of a bundle’s Resources directory.
- [`CFBundleCopySharedFrameworksURL(_:)`](cfbundlecopysharedframeworksurl(__)~1e55df.md) — Returns the location of a bundle’s shared frameworks directory.
- [`CFBundleCopySharedSupportURL(_:)`](cfbundlecopysharedsupporturl(__)~4d4f68.md) — Returns the location of a bundle’s shared support files directory.
