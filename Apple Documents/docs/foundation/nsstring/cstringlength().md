---
title: "cStringLength()"
path: /documentation/foundation/nsstring/cstringlength()
url: https://developer.apple.com/documentation/foundation/nsstring/cstringlength()
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 2.0), iPadOS 2.0+ (deprecated 2.0), Mac Catalyst 2.0+ (deprecated 2.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# cStringLength()

*Instance Method*

Returns the length in char-sized units of the receiver’s C-string representation in the default C-string encoding.

**Availability:** iOS 2.0+ (deprecated 2.0), iPadOS 2.0+ (deprecated 2.0), Mac Catalyst 2.0+ (deprecated 2.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
func cStringLength() -> Int
```

## Discussion

Raises if the receiver can’t be represented in the default C-string encoding without loss of information. You can also use [`canBeConverted(to:)`](canbeconverted(to_)~0a3eff.md) to check whether a string can be losslessly converted to the default C-string encoding. If it can’t, use [`lossyCString()`](lossycstring().md) to get a C-string representation with some loss of information, then check its length explicitly using the ANSI function `strlen()`.

## See Also

### Related Documentation

- [`utf8String`](utf8string.md) — A null-terminated UTF8 representation of the string.
- [`maximumLengthOfBytes(using:)`](maximumlengthofbytes(using_)~edb80a.md) — Returns the maximum number of bytes needed to store the receiver in a given encoding.
- [`lengthOfBytes(using:)`](lengthofbytes(using_)~fc7762.md) — Returns the number of bytes required to store the receiver in a given encoding.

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
- [`getCString(_:)`](getcstring(__)~e121d4.md) — Invokes [`getCString(_:maxLength:range:remaining:)`](getcstring(__maxlength_range_remaining_)~31c2ca.md) with `NSMaximumStringLength` as the maximum length, the receiver’s entire extent as the range, and `NULL` for the remaining range. *(deprecated)*
