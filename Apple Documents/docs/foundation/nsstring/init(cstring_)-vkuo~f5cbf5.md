---
title: "init(CString:)"
path: /documentation/foundation/nsstring/init(cstring:)-vkuo
url: https://developer.apple.com/documentation/foundation/nsstring/init(cstring:)-vkuo
kind: init
module: Foundation
platforms: "iOS 2.0+ (deprecated 2.0), iPadOS 2.0+ (deprecated 2.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# init(CString:)

*Initializer*

Initializes the receiver, a newly allocated `NSString` object, by converting the data in a given C-string from the default C-string encoding into the Unicode character encoding.

**Availability:** iOS 2.0+ (deprecated 2.0), iPadOS 2.0+ (deprecated 2.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
convenience init?(CString bytes: UnsafePointer<CChar>)
```

## Discussion

`cString` must be a zero-terminated C string in the default C string encoding, and may not be `NULL`. Returns an initialized object, which might be different from the original receiver.

To create an immutable string from an immutable C string buffer, do not attempt to use this method. Instead, use [`init(CStringNoCopy:length:freeWhenDone:)`](init(cstringnocopy_length_freewhendone_)-86dm2~5d049a.md).

## See Also

### Deprecated

- [`string(withCString:)`](string(withcstring_)~09691f.md) — Creates a new string using a given C-string. *(deprecated)*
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
- [`getCString(_:)`](getcstring(__)~e121d4.md) — Invokes [`getCString(_:maxLength:range:remaining:)`](getcstring(__maxlength_range_remaining_)~31c2ca.md) with `NSMaximumStringLength` as the maximum length, the receiver’s entire extent as the range, and `NULL` for the remaining range. *(deprecated)*
