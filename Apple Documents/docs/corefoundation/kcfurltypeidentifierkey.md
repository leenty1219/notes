---
title: "kCFURLTypeIdentifierKey"
path: /documentation/corefoundation/kcfurltypeidentifierkey
url: https://developer.apple.com/documentation/corefoundation/kcfurltypeidentifierkey
kind: var
module: Core Foundation
platforms: "iOS 4.0+ (deprecated 27.2), iPadOS 4.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.6+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# kCFURLTypeIdentifierKey

*Global Variable*

Key for the resource’s uniform type identifier (UTI), returned as a `CFString` object.

**Availability:** iOS 4.0+ (deprecated 27.2), iPadOS 4.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.6+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
let kCFURLTypeIdentifierKey: CFString!
```

## See Also

### Constants

- [`kCFURLNameKey`](kcfurlnamekey.md) — Key for the resource’s name in the file system, returned as a `CFString` object.
- [`kCFURLLocalizedNameKey`](kcfurllocalizednamekey.md) — Key for the resource’s localized or extension-hidden name, retuned as a `CFString` object.
- [`kCFURLPathKey`](kcfurlpathkey.md) — A `CFString` value containing the URL’s path as a file system path. (read-only)
- [`kCFURLIsRegularFileKey`](kcfurlisregularfilekey.md) — Key for determining whether the resource is a regular file, as opposed to a directory or a symbolic link. Returned as a `CFBoolean` object.
- [`kCFURLIsDirectoryKey`](kcfurlisdirectorykey.md) — Key for determining whether the resource is a directory, returned as a `CFBoolean` object.
- [`kCFURLIsSymbolicLinkKey`](kcfurlissymboliclinkkey.md) — Key for determining whether the resource is a symbolic link, returned as a `CFBoolean` object.
- [`kCFURLIsVolumeKey`](kcfurlisvolumekey.md) — Key for determining whether the resource is the root directory of a volume, returned as a `CFBoolean` object.
- [`kCFURLIsPackageKey`](kcfurlispackagekey.md) — Key for determining whether the resource is a packaged directory, returned as a `CFBoolean` object.
- [`kCFURLIsSystemImmutableKey`](kcfurlissystemimmutablekey.md) — Key for determining whether the resource’s system immutable bit is set, returned as a `CFBoolean` object.
- [`kCFURLIsUserImmutableKey`](kcfurlisuserimmutablekey.md) — Key for determining whether the resource’s user immutable bit is set, returned as a `CFBoolean` object.
- [`kCFURLIsHiddenKey`](kcfurlishiddenkey.md) — Key for determining whether the resource is normally not displayed to users, returned as a `CFBoolean` object.
- [`kCFURLHasHiddenExtensionKey`](kcfurlhashiddenextensionkey.md) — Key for determining whether the resource’s extension is normally removed from its localized name, returned as a `CFBoolean` object.
- [`kCFURLCreationDateKey`](kcfurlcreationdatekey.md) — Key for the resource’s creation date, returned as a `CFDate` object if the volume supports creation dates, or `nil` if creation dates are unsupported.
- [`kCFURLContentAccessDateKey`](kcfurlcontentaccessdatekey.md) — Key for the last time the resource was accessed, returned as a `CFDate` object if the volume supports access dates, or `nil` if access dates are unsupported.
- [`kCFURLContentModificationDateKey`](kcfurlcontentmodificationdatekey.md) — Key for the last time the resource was modified, returned as a `CFDate` object if the volume supports modification dates, or `nil` if modification dates are unsupported.
