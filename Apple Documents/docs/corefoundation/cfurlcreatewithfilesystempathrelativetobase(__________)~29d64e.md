---
title: "CFURLCreateWithFileSystemPathRelativeToBase(_:_:_:_:_:)"
path: /documentation/corefoundation/cfurlcreatewithfilesystempathrelativetobase(_:_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfurlcreatewithfilesystempathrelativetobase(_:_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFURLCreateWithFileSystemPathRelativeToBase(_:_:_:_:_:)

*Function*

Creates a `CFURL` object using a local file system path string relative to a base URL.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFURLCreateWithFileSystemPathRelativeToBase(_ allocator: CFAllocator!, _ filePath: CFString!, _ pathStyle: CFURLPathStyle, _ isDirectory: Bool, _ baseURL: CFURL!) -> CFURL!
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new `CFURL` object. Pass `NULL` or [`kCFAllocatorDefault`](kcfallocatordefault.md) to use the current default allocator.
- `filePath`: The path string to convert to a `CFURL` object.
- `pathStyle`: The operating system path style used in the `filePath` string. See [`CFURLPathStyle`](cfurlpathstyle.md) for a list of possible values.
- `isDirectory`: A Boolean value that specifies whether `filePath` is treated as a directory path when resolving against relative path components. Pass `true` if the pathname indicates a directory, `false` otherwise.
- `baseURL`: The base URL against which to resolve the `filePath`.

## Return Value

A new `CFURL` object. Ownership follows the create rule. See [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

This function takes a path name in the form of a `CFString` object, resolves it against a base URL, and returns a new `CFURL` object containing the result.

## See Also

### Creating a CFURL

- [`CFURLCopyAbsoluteURL(_:)`](cfurlcopyabsoluteurl(__)~83b629.md) — Creates a new `CFURL` object by resolving the relative portion of a URL against its base.
- [`CFURLCreateAbsoluteURLWithBytes(_:_:_:_:_:_:)`](cfurlcreateabsoluteurlwithbytes(____________)~4936d1.md) — Creates a new `CFURL` object by resolving the relative portion of a URL, specified as bytes, against its given base URL.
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
- [`CFURLCreateWithString(_:_:_:)`](cfurlcreatewithstring(______)~c66b82.md) — Creates a `CFURL` object using a given `CFString` object.
