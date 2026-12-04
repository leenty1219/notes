---
title: "CFURLCreateCopyAppendingPathComponent(_:_:_:_:)"
path: /documentation/corefoundation/cfurlcreatecopyappendingpathcomponent(_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfurlcreatecopyappendingpathcomponent(_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFURLCreateCopyAppendingPathComponent(_:_:_:_:)

*Function*

Creates a copy of a given URL and appends a path component.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFURLCreateCopyAppendingPathComponent(_ allocator: CFAllocator!, _ url: CFURL!, _ pathComponent: CFString!, _ isDirectory: Bool) -> CFURL!
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new `CFURL` object. Pass `NULL` or [`kCFAllocatorDefault`](kcfallocatordefault.md) to use the current default allocator.
- `url`: The `CFURL` object to which to append a path component.
- `pathComponent`: The path component to append to `url`.
- `isDirectory`: A Boolean value that specifies whether the string is treated as a directory path when resolving against relative path components. Pass `true` if the new component indicates a directory, `false` otherwise.

## Return Value

A copy of `url` appended with `pathComponent`. Ownership follows the create rule. See [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

The `isDirectory` argument specifies whether or not the new path component points to a file or a to directory. Note that the URL syntax for a directory and for a file at otherwise the same location are slightly different—directory URLs must end in “/”. If you have the URL `http://www.apple.com/foo/` and you append the path component `bar`, then if `isDirectory` is [`true`](../swift/true.md) then the resulting URL is `http://www.apple.com/foo/bar/`, whereas if `isDirectory` is [`false`](../swift/false.md) then the resulting URL is `http://www.apple.com/foo/bar`. This difference is particularly important if you resolve another URL against this new URL. `file.html` relative to `http://www.apple.com/foo/bar` is `http://www.apple.com/foo/file.html`, whereas `file.html` relative to `http://www.apple.com/foo/bar/` is `http://www.apple.com/foo/bar/file.html`.

## See Also

### Creating a CFURL

- [`CFURLCopyAbsoluteURL(_:)`](cfurlcopyabsoluteurl(__)~83b629.md) — Creates a new `CFURL` object by resolving the relative portion of a URL against its base.
- [`CFURLCreateAbsoluteURLWithBytes(_:_:_:_:_:_:)`](cfurlcreateabsoluteurlwithbytes(____________)~4936d1.md) — Creates a new `CFURL` object by resolving the relative portion of a URL, specified as bytes, against its given base URL.
- [`CFURLCreateByResolvingBookmarkData(_:_:_:_:_:_:_:)`](cfurlcreatebyresolvingbookmarkdata(______________)~230a78.md) — Returns a new URL made by resolving bookmark data.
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
