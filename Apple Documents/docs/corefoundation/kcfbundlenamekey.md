---
title: "kCFBundleNameKey"
path: /documentation/corefoundation/kcfbundlenamekey
url: https://developer.apple.com/documentation/corefoundation/kcfbundlenamekey
kind: var
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# kCFBundleNameKey

*Global Variable*

The human-readable name of the bundle.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
let kCFBundleNameKey: CFString!
```

## Discussion

This key is often found in the `InfoPlist.strings` since it is usually localized.

## See Also

### Constants

- [`kCFBundleInfoDictionaryVersionKey`](kcfbundleinfodictionaryversionkey.md) — The version of the information property list format.
- [`kCFBundleExecutableKey`](kcfbundleexecutablekey.md) — The name of the executable in this bundle (if any).
- [`kCFBundleIdentifierKey`](kcfbundleidentifierkey.md) — The bundle identifier.
- [`kCFBundleVersionKey`](kcfbundleversionkey.md) — The version number of the bundle.
- [`kCFBundleDevelopmentRegionKey`](kcfbundledevelopmentregionkey.md) — The name of the development language of the bundle.
- [`kCFBundleLocalizationsKey`](kcfbundlelocalizationskey.md) — Allows an unbundled application that handles localization itself to specify which localizations it has available.
