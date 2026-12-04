---
title: "write(to:atomically:)"
path: /documentation/foundation/nsstring/write(to:atomically:)
url: https://developer.apple.com/documentation/foundation/nsstring/write(to:atomically:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 2.0), iPadOS 2.0+ (deprecated 2.0), Mac Catalyst 2.0+ (deprecated 2.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# write(to:atomically:)

*Instance Method*

Writes the contents of the receiver to the location specified by a given URL.

**Availability:** iOS 2.0+ (deprecated 2.0), iPadOS 2.0+ (deprecated 2.0), Mac Catalyst 2.0+ (deprecated 2.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
func write(to url: URL, atomically: Bool) -> Bool
```

## Return Value

[`true`](../../swift/true.md) if the location is written successfully, otherwise [`false`](../../swift/false.md).

## Discussion

If `atomically` is [`true`](../../swift/true.md), the receiver is written to an auxiliary location, and then the auxiliary location is renamed to `aURL`. If `atomically` is [`false`](../../swift/false.md), the receiver is written directly to `aURL`. The [`true`](../../swift/true.md) option guarantees that `aURL`, if it exists at all, won’t be corrupted even if the system should crash during writing.

The `atomically` parameter is ignored if `aURL` is not of a type that can be accessed atomically.

## See Also

### Related Documentation

- [`write(to:atomically:encoding:)`](write(to_atomically_encoding_)~056e10.md) — Writes the contents of the receiver to the URL specified by `url` using the specified encoding.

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
- [`getCharacters(_:)`](getcharacters(__)~172357.md) — Copies all characters from the receiver into a given buffer. *(deprecated)*
- [`cString()`](cstring().md) — Returns a representation of the receiver as a C string in the default C-string encoding. *(deprecated)*
- [`lossyCString()`](lossycstring().md) — Returns a representation of the receiver as a C string in the default C-string encoding, possibly losing information in converting to that encoding. *(deprecated)*
- [`cStringLength()`](cstringlength().md) — Returns the length in char-sized units of the receiver’s C-string representation in the default C-string encoding. *(deprecated)*
- [`getCString(_:)`](getcstring(__)~e121d4.md) — Invokes [`getCString(_:maxLength:range:remaining:)`](getcstring(__maxlength_range_remaining_)~31c2ca.md) with `NSMaximumStringLength` as the maximum length, the receiver’s entire extent as the range, and `NULL` for the remaining range. *(deprecated)*
