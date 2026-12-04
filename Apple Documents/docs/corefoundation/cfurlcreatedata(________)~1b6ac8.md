---
title: "CFURLCreateData(_:_:_:_:)"
path: /documentation/corefoundation/cfurlcreatedata(_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfurlcreatedata(_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFURLCreateData(_:_:_:_:)

*Function*

Creates a `CFData` object containing the content of a given URL.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFURLCreateData(_ allocator: CFAllocator!, _ url: CFURL!, _ encoding: CFStringEncoding, _ escapeWhitespace: Bool) -> CFData!
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new `CFData` object. Pass `NULL` or [`kCFAllocatorDefault`](kcfallocatordefault.md) to use the current default allocator.
- `url`: The URL to convert into a `CFData` object.
- `encoding`: The string encoding to use when converting `url` into a `CFData` object.
- `escapeWhitespace`: `true` if you want to escape whitespace characters in the URL, `false` otherwise.

## Return Value

A new `CFData` object containing the content of `url`. Ownership follows the create rule. See [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

This function escapes any character that is not 7-bit ASCII with the byte-code for the given encoding. If `escapeWhitespace` is `true`, whitespace characters (’ ’, ‘\t’, ‘\r’, ‘\n’) will be escaped as well. This is desirable if you want to embed the URL into a larger text stream like HTML.

## See Also

### Converting URLs to Other Representations

- [`CFURLCreateStringByAddingPercentEscapes(_:_:_:_:_:)`](cfurlcreatestringbyaddingpercentescapes(__________)~1a2790.md) — Creates a copy of a string, replacing certain characters with the equivalent percent escape sequence based on the specified encoding. *(deprecated)*
- [`CFURLCreateStringByReplacingPercentEscapes(_:_:_:)`](cfurlcreatestringbyreplacingpercentescapes(______)~eb59ff.md) — Creates a new string by replacing any percent escape sequences with their character equivalent.
- [`CFURLCreateStringByReplacingPercentEscapesUsingEncoding(_:_:_:_:)`](cfurlcreatestringbyreplacingpercentescapesusingencoding(________)~5530c0.md) — Creates a new string by replacing any percent escape sequences with their character equivalent. *(deprecated)*
- [`CFURLGetFileSystemRepresentation(_:_:_:_:)`](cfurlgetfilesystemrepresentation(________)~0b7e39.md) — Fills a buffer with the file system’s native string representation of a given URL’s path.
- [`CFURLGetFSRef(_:_:)`](cfurlgetfsref(____)~bc9151.md) — Converts a given URL to a file or directory object. *(deprecated)*
- [`CFURLGetString(_:)`](cfurlgetstring(__)~c677d2.md) — Returns the URL as a `CFString` object.
