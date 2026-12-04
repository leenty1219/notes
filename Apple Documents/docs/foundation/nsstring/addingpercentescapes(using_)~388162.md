---
title: "addingPercentEscapes(using:)"
path: /documentation/foundation/nsstring/addingpercentescapes(using:)
url: https://developer.apple.com/documentation/foundation/nsstring/addingpercentescapes(using:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 9.0), iPadOS 2.0+ (deprecated 9.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.11), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# addingPercentEscapes(using:)

*Instance Method*

Returns a representation of the receiver using a given encoding to determine the percent escapes necessary to convert the receiver into a legal URL string.

**Availability:** iOS 2.0+ (deprecated 9.0), iPadOS 2.0+ (deprecated 9.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.11), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
func addingPercentEscapes(using enc: UInt) -> String?
```

## Parameters

- `enc`: The encoding to use for the returned string. If you are uncertain of the correct encoding you should use [`NSUTF8StringEncoding`](../nsutf8stringencoding.md).

## Return Value

A representation of the receiver using `encoding` to determine the percent escapes necessary to convert the receiver into a legal URL string. Returns `nil` if `encoding` cannot encode a particular character.

## Discussion

It may be difficult to use this function to “clean up” unescaped or partially escaped URL strings where sequences are unpredictable. See [`CFURLCreateStringByAddingPercentEscapes(_:_:_:_:_:)`](../../corefoundation/cfurlcreatestringbyaddingpercentescapes(__________)~1a2790.md) for more information.

## See Also

### Related Documentation

- [`addingPercentEncoding(withAllowedCharacters:)`](addingpercentencoding(withallowedcharacters_)~7da568.md) — Returns a new string made from the receiver by replacing all characters not in the specified set with percent-encoded characters.
- [`removingPercentEncoding`](removingpercentencoding.md) — Returns a new string made from the receiver by replacing all percent encoded sequences with the matching UTF-8 characters.

### Deprecated

- [`string(withCString:)`](string(withcstring_)~09691f.md) — Creates a new string using a given C-string. *(deprecated)*
- [`init(CString:)`](init(cstring_)-vkuo~f5cbf5.md) — Initializes the receiver, a newly allocated `NSString` object, by converting the data in a given C-string from the default C-string encoding into the Unicode character encoding. *(deprecated)*
- [`string(withCString:length:)`](string(withcstring_length_)~cab81e.md) — Returns a string containing the characters in a given C-string. *(deprecated)*
- [`init(CString:length:)`](init(cstring_length_)-5ure3~142561.md) — Initializes the receiver, a newly allocated `NSString` object, by converting the data in a given C-string from the default C-string encoding into the Unicode character encoding. *(deprecated)*
- [`init(CStringNoCopy:length:freeWhenDone:)`](init(cstringnocopy_length_freewhendone_)-86dm2~5d049a.md) — Initializes the receiver, a newly allocated `NSString` object, by converting the data in a given C-string from the default C-string encoding into the Unicode character encoding. *(deprecated)*
- [`string(withContentsOfFile:)`](string(withcontentsoffile_)~aee898.md) — Returns a string created by reading data from the file named by a given path. *(deprecated)*
- [`init(contentsOfFile:)`](init(contentsoffile_)~e5815b.md) — Initializes the receiver, a newly allocated `NSString` object, by reading data from the file named by `path`. *(deprecated)*
- [`string(withContentsOf:)`](string(withcontentsof_)~ac1928.md) — Returns a string created by reading data from the file named by a given URL. *(deprecated)*
- [`init(contentsOfURL:)`](init(contentsofurl_)~9663fe.md) — Initializes the receiver, a newly allocated `NSString` object, by reading data from the location named by a given URL. *(deprecated)*
- [`write(toFile:atomically:)`](write(tofile_atomically_)~b6f42a.md) — Writes the contents of the receiver to the file specified by a given path. *(deprecated)*
- [`write(to:atomically:)`](write(to_atomically_)~8021e2.md) — Writes the contents of the receiver to the location specified by a given URL. *(deprecated)*
- [`getCharacters(_:)`](getcharacters(__)~172357.md) — Copies all characters from the receiver into a given buffer. *(deprecated)*
- [`cString()`](cstring().md) — Returns a representation of the receiver as a C string in the default C-string encoding. *(deprecated)*
- [`lossyCString()`](lossycstring().md) — Returns a representation of the receiver as a C string in the default C-string encoding, possibly losing information in converting to that encoding. *(deprecated)*
- [`cStringLength()`](cstringlength().md) — Returns the length in char-sized units of the receiver’s C-string representation in the default C-string encoding. *(deprecated)*
