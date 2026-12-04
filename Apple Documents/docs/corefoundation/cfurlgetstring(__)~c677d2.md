---
title: "CFURLGetString(_:)"
path: /documentation/corefoundation/cfurlgetstring(_:)
url: https://developer.apple.com/documentation/corefoundation/cfurlgetstring(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFURLGetString(_:)

*Function*

Returns the URL as a `CFString` object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFURLGetString(_ anURL: CFURL!) -> CFString!
```

## Parameters

- `anURL`: The `CFURL` object to convert into a `CFString` object.

## Return Value

A string representation of `anURL`. Ownership follows the get rule. See [The Get Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-SW1).

## See Also

### Converting URLs to Other Representations

- [`CFURLCreateData(_:_:_:_:)`](cfurlcreatedata(________)~1b6ac8.md) — Creates a `CFData` object containing the content of a given URL.
- [`CFURLCreateStringByAddingPercentEscapes(_:_:_:_:_:)`](cfurlcreatestringbyaddingpercentescapes(__________)~1a2790.md) — Creates a copy of a string, replacing certain characters with the equivalent percent escape sequence based on the specified encoding. *(deprecated)*
- [`CFURLCreateStringByReplacingPercentEscapes(_:_:_:)`](cfurlcreatestringbyreplacingpercentescapes(______)~eb59ff.md) — Creates a new string by replacing any percent escape sequences with their character equivalent.
- [`CFURLCreateStringByReplacingPercentEscapesUsingEncoding(_:_:_:_:)`](cfurlcreatestringbyreplacingpercentescapesusingencoding(________)~5530c0.md) — Creates a new string by replacing any percent escape sequences with their character equivalent. *(deprecated)*
- [`CFURLGetFileSystemRepresentation(_:_:_:_:)`](cfurlgetfilesystemrepresentation(________)~0b7e39.md) — Fills a buffer with the file system’s native string representation of a given URL’s path.
- [`CFURLGetFSRef(_:_:)`](cfurlgetfsref(____)~bc9151.md) — Converts a given URL to a file or directory object. *(deprecated)*
