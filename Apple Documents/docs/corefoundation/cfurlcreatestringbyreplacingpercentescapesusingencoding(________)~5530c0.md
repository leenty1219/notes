---
title: "CFURLCreateStringByReplacingPercentEscapesUsingEncoding(_:_:_:_:)"
path: /documentation/corefoundation/cfurlcreatestringbyreplacingpercentescapesusingencoding(_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfurlcreatestringbyreplacingpercentescapesusingencoding(_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS 2.0+ (deprecated 9.0), iPadOS 2.0+ (deprecated 9.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.11), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# CFURLCreateStringByReplacingPercentEscapesUsingEncoding(_:_:_:_:)

*Function*

Creates a new string by replacing any percent escape sequences with their character equivalent.

**Availability:** iOS 2.0+ (deprecated 9.0), iPadOS 2.0+ (deprecated 9.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.11), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
func CFURLCreateStringByReplacingPercentEscapesUsingEncoding(_ allocator: CFAllocator!, _ origString: CFString!, _ charsToLeaveEscaped: CFString!, _ encoding: CFStringEncoding) -> CFString!
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new `CFString` object. Pass `NULL` or [`kCFAllocatorDefault`](kcfallocatordefault.md) to use the current default allocator.
- `origString`: The `CFString` object to be copied and modified.
- `charsToLeaveEscaped`: Characters whose percent escape sequences, such as `%20` for a space character, you want to leave intact. Pass `NULL` to specify that no percent escapes be replaced, or the empty string (`CFSTR("")`) to specify that all be replaced.
- `encoding`: Specifies the encoding to use when interpreting percent escapes. If you are uncertain of the correct encoding, you should use UTF-8 ([`CFStringBuiltInEncodings.UTF8`](cfstringbuiltinencodings/utf8.md)), which is the encoding designated by RFC 3986 as the correct encoding for use in URLs.

## Return Value

A new `CFString` object, or `NULL` if the percent escapes cannot be converted to characters, assuming the encoding given by `encoding`. If no characters need to be replaced, this function returns the original string with its reference count incremented. Ownership follows the create rule. See [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Converting URLs to Other Representations

- [`CFURLCreateData(_:_:_:_:)`](cfurlcreatedata(________)~1b6ac8.md) — Creates a `CFData` object containing the content of a given URL.
- [`CFURLCreateStringByAddingPercentEscapes(_:_:_:_:_:)`](cfurlcreatestringbyaddingpercentescapes(__________)~1a2790.md) — Creates a copy of a string, replacing certain characters with the equivalent percent escape sequence based on the specified encoding. *(deprecated)*
- [`CFURLCreateStringByReplacingPercentEscapes(_:_:_:)`](cfurlcreatestringbyreplacingpercentescapes(______)~eb59ff.md) — Creates a new string by replacing any percent escape sequences with their character equivalent.
- [`CFURLGetFileSystemRepresentation(_:_:_:_:)`](cfurlgetfilesystemrepresentation(________)~0b7e39.md) — Fills a buffer with the file system’s native string representation of a given URL’s path.
- [`CFURLGetFSRef(_:_:)`](cfurlgetfsref(____)~bc9151.md) — Converts a given URL to a file or directory object. *(deprecated)*
- [`CFURLGetString(_:)`](cfurlgetstring(__)~c677d2.md) — Returns the URL as a `CFString` object.
