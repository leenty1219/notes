---
title: "kCFURLIsMountTriggerKey"
path: /documentation/corefoundation/kcfurlismounttriggerkey
url: https://developer.apple.com/documentation/corefoundation/kcfurlismounttriggerkey
kind: var
module: Core Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kCFURLIsMountTriggerKey

*Global Variable*

Key for determining whether the URL is a file system trigger directory, returned as a `CFBoolean` object. Traversing or opening a file system trigger directory causes an attempt to mount a file system on the directory.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kCFURLIsMountTriggerKey: CFString!
```

## See Also

### Constants

- [`kCFURLFileAllocatedSizeKey`](kcfurlfileallocatedsizekey.md) — Key for the total size allocated on disk for the file, returned as an `CFNumber` object.
- [`kCFURLFileSizeKey`](kcfurlfilesizekey.md) — Key for the file’s size in bytes, returned as a `CFNumber` object.
- [`kCFURLIsAliasFileKey`](kcfurlisaliasfilekey.md) — Key for determining whether the file is an alias, returned as a `CFBoolean` object.
- [`kCFURLTotalFileAllocatedSizeKey`](kcfurltotalfileallocatedsizekey.md) — Key for the total allocated size of the file in bytes, returned as a `CFNumber` object. This includes the size of any file metadata.
- [`kCFURLTotalFileSizeKey`](kcfurltotalfilesizekey.md) — Key for the total displayable size of the file in bytes, returned as a `CFNumber` object. This includes the size of any file metadata.
