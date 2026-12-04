---
title: "kCFBundleDevelopmentRegionKey"
path: /documentation/corefoundation/kcfbundledevelopmentregionkey
url: https://developer.apple.com/documentation/corefoundation/kcfbundledevelopmentregionkey
kind: var
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# kCFBundleDevelopmentRegionKey

*Global Variable*

The name of the development language of the bundle.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
let kCFBundleDevelopmentRegionKey: CFString!
```

## Discussion

When CFBundle looks for resources, the fallback is to look in the lproj whose name is given by the `kCFBundleDevelopmentRegionKey` in the `Info.plist` file. You must, therefore, ensure that a bundle contains an lproj with that exact name containing a copy of every localized resource, otherwise CFBundle cannot guarantee the fallback mechanism will work.

## See Also

### Constants

- [`kCFBundleInfoDictionaryVersionKey`](kcfbundleinfodictionaryversionkey.md) — The version of the information property list format.
- [`kCFBundleExecutableKey`](kcfbundleexecutablekey.md) — The name of the executable in this bundle (if any).
- [`kCFBundleIdentifierKey`](kcfbundleidentifierkey.md) — The bundle identifier.
- [`kCFBundleVersionKey`](kcfbundleversionkey.md) — The version number of the bundle.
- [`kCFBundleNameKey`](kcfbundlenamekey.md) — The human-readable name of the bundle.
- [`kCFBundleLocalizationsKey`](kcfbundlelocalizationskey.md) — Allows an unbundled application that handles localization itself to specify which localizations it has available.
