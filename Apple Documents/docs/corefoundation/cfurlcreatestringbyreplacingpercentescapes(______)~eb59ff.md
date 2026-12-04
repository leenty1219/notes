---
title: "CFURLCreateStringByReplacingPercentEscapes(_:_:_:)"
path: /documentation/corefoundation/cfurlcreatestringbyreplacingpercentescapes(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfurlcreatestringbyreplacingpercentescapes(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFURLCreateStringByReplacingPercentEscapes(_:_:_:)

*Function*

Creates a new string by replacing any percent escape sequences with their character equivalent.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFURLCreateStringByReplacingPercentEscapes(_ allocator: CFAllocator!, _ originalString: CFString!, _ charactersToLeaveEscaped: CFString!) -> CFString!
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new `CFString` object. Pass `NULL` or [`kCFAllocatorDefault`](kcfallocatordefault.md) to use the current default allocator.
- `originalString`: The `CFString` object to be copied and modified.
- `charactersToLeaveEscaped`: Characters whose percent escape sequences, such as `%20` for a space character, you want to leave intact. Pass `NULL` to specify that no percent escapes be replaced, or the empty string (`CFSTR("")`) to specify that all be replaced.

## Return Value

A new `CFString` object, or `NULL` if the percent escapes cannot be converted to characters, assuming UTF-8 encoding. If no characters need to be replaced, this function returns the original string with its reference count incremented. Ownership follows the create rule. See [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Converting URLs to Other Representations

- [`CFURLCreateData(_:_:_:_:)`](cfurlcreatedata(________)~1b6ac8.md) — Creates a `CFData` object containing the content of a given URL.
- [`CFURLCreateStringByAddingPercentEscapes(_:_:_:_:_:)`](cfurlcreatestringbyaddingpercentescapes(__________)~1a2790.md) — Creates a copy of a string, replacing certain characters with the equivalent percent escape sequence based on the specified encoding. *(deprecated)*
- [`CFURLCreateStringByReplacingPercentEscapesUsingEncoding(_:_:_:_:)`](cfurlcreatestringbyreplacingpercentescapesusingencoding(________)~5530c0.md) — Creates a new string by replacing any percent escape sequences with their character equivalent. *(deprecated)*
- [`CFURLGetFileSystemRepresentation(_:_:_:_:)`](cfurlgetfilesystemrepresentation(________)~0b7e39.md) — Fills a buffer with the file system’s native string representation of a given URL’s path.
- [`CFURLGetFSRef(_:_:)`](cfurlgetfsref(____)~bc9151.md) — Converts a given URL to a file or directory object. *(deprecated)*
- [`CFURLGetString(_:)`](cfurlgetstring(__)~c677d2.md) — Returns the URL as a `CFString` object.
