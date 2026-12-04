---
title: "CFURLCreateAbsoluteURLWithBytes(_:_:_:_:_:_:)"
path: /documentation/corefoundation/cfurlcreateabsoluteurlwithbytes(_:_:_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfurlcreateabsoluteurlwithbytes(_:_:_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFURLCreateAbsoluteURLWithBytes(_:_:_:_:_:_:)

*Function*

Creates a new `CFURL` object by resolving the relative portion of a URL, specified as bytes, against its given base URL.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFURLCreateAbsoluteURLWithBytes(_ alloc: CFAllocator!, _ relativeURLBytes: UnsafePointer<UInt8>!, _ length: CFIndex, _ encoding: CFStringEncoding, _ baseURL: CFURL!, _ useCompatibilityMode: Bool) -> CFURL!
```

## Parameters

- `alloc`: The allocator to use to allocate memory for the new `CFURL` object. Pass `NULL` or [`kCFAllocatorDefault`](kcfallocatordefault.md) to use the current default allocator.
- `relativeURLBytes`: The character bytes that represent a relative URL to convert into a `CFURL` object.
- `length`: The number of bytes in `relativeURLBytes`.
- `encoding`: The string encoding of the `relativeURLBytes` string. This encoding is also used to interpret percent escape sequences.
- `baseURL`: The URL to which `relativeURLBytes` is relative.
- `useCompatibilityMode`: If `true`, the rules historically used on the web are used to resolve the string specified by the `relativeURLBytes` parameter against `baseURL`. These rules are generally listed in the RFC as optional or alternate interpretations. Otherwise, the strict rules from the RFC are used.

## Return Value

A new `CFURL` object, or `NULL` if `relativeURLBytes` cannot be made absolute. Ownership follows the create rule. See [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

This function interprets the provided bytes using the specified string encoding to create the relative portion of the URL’s address.

> **Note**
>
>  This function does not support string encoding which isn’t a superset of ASCII encoding. Both [`CFURLGetBytes(_:_:_:)`](cfurlgetbytes(______)~d56dc4.md) and [`CFURLGetByteRangeForComponent(_:_:_:)`](cfurlgetbyterangeforcomponent(______)~3f9b82.md) require 7-bit ASCII characters to be stored in a single 8-bit byte. The following [`CFStringEncodings`](cfstringencodings.md) can be used: [`CFStringBuiltInEncodings.macRoman`](cfstringbuiltinencodings/macroman.md), [`CFStringBuiltInEncodings.windowsLatin1`](cfstringbuiltinencodings/windowslatin1.md), [`CFStringBuiltInEncodings.isoLatin1`](cfstringbuiltinencodings/isolatin1.md), [`CFStringBuiltInEncodings.nextStepLatin`](cfstringbuiltinencodings/nextsteplatin.md), [`CFStringBuiltInEncodings.ASCII`](cfstringbuiltinencodings/ascii.md) and [`CFStringBuiltInEncodings.UTF8`](cfstringbuiltinencodings/utf8.md).

## See Also

### Creating a CFURL

- [`CFURLCopyAbsoluteURL(_:)`](cfurlcopyabsoluteurl(__)~83b629.md) — Creates a new `CFURL` object by resolving the relative portion of a URL against its base.
- [`CFURLCreateByResolvingBookmarkData(_:_:_:_:_:_:_:)`](cfurlcreatebyresolvingbookmarkdata(______________)~230a78.md) — Returns a new URL made by resolving bookmark data.
- [`CFURLCreateCopyAppendingPathComponent(_:_:_:_:)`](cfurlcreatecopyappendingpathcomponent(________)~43b34b.md) — Creates a copy of a given URL and appends a path component.
- [`CFURLCreateCopyAppendingPathExtension(_:_:_:)`](cfurlcreatecopyappendingpathextension(______)~de85ee.md) — Creates a copy of a given URL and appends a path extension.
- [`CFURLCreateCopyDeletingLastPathComponent(_:_:)`](cfurlcreatecopydeletinglastpathcomponent(____)~9a72b8.md) — Creates a copy of a given URL with the last path component deleted.
- [`CFURLCreateCopyDeletingPathExtension(_:_:)`](cfurlcreatecopydeletingpathextension(____)~1bf998.md) — Creates a copy of a given URL with its last path extension removed.
- [`CFURLCreateFilePathURL(_:_:_:)`](cfurlcreatefilepathurl(______)~5f9fbf.md) — Returns a new file path URL that refers to the same resource as a specified URL.
- [`CFURLCreateFileReferenceURL(_:_:_:)`](cfurlcreatefilereferenceurl(______)~6f5632.md) — Returns a new file reference URL that points to the same resource as a specified URL.
- [`CFURLCreateFromFileSystemRepresentation(_:_:_:_:)`](cfurlcreatefromfilesystemrepresentation(________)~ec71e6.md) — Creates a new `CFURL` object for a file system entity using the native representation.
- [`CFURLCreateFromFileSystemRepresentationRelativeToBase(_:_:_:_:_:)`](cfurlcreatefromfilesystemrepresentationrelativetobase(__________)~bd0dd8.md) — Creates a `CFURL` object from a native character string path relative to a base URL.
- [`CFURLCreateFromFSRef(_:_:)`](cfurlcreatefromfsref(____)~854dc8.md) — Creates a URL from a given directory or file. *(deprecated)*
- [`CFURLCreateWithBytes(_:_:_:_:_:)`](cfurlcreatewithbytes(__________)~9d6ac1.md) — Creates a `CFURL` object using a given character bytes.
- [`CFURLCreateWithFileSystemPath(_:_:_:_:)`](cfurlcreatewithfilesystempath(________)~c5ee51.md) — Creates a `CFURL` object using a local file system path string.
- [`CFURLCreateWithFileSystemPathRelativeToBase(_:_:_:_:_:)`](cfurlcreatewithfilesystempathrelativetobase(__________)~29d64e.md) — Creates a `CFURL` object using a local file system path string relative to a base URL.
- [`CFURLCreateWithString(_:_:_:)`](cfurlcreatewithstring(______)~c66b82.md) — Creates a `CFURL` object using a given `CFString` object.
