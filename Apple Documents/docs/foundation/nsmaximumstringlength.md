---
title: "NSMaximumStringLength"
path: /documentation/foundation/nsmaximumstringlength
url: https://developer.apple.com/documentation/foundation/nsmaximumstringlength
kind: macro
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSMaximumStringLength

*Macro*

Maximum number of characters in an `NSString` object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
#define NSMaximumStringLength
```

## See Also

### Deprecated

- [`string(withCString:)`](nsstring/string(withcstring_)~09691f.md) — Creates a new string using a given C-string. *(deprecated)*
- [`string(withCString:length:)`](nsstring/string(withcstring_length_)~cab81e.md) — Returns a string containing the characters in a given C-string. *(deprecated)*
- [`string(withContentsOfFile:)`](nsstring/string(withcontentsoffile_)~aee898.md) — Returns a string created by reading data from the file named by a given path. *(deprecated)*
- [`init(contentsOfFile:)`](nsstring/init(contentsoffile_)~e5815b.md) — Initializes the receiver, a newly allocated `NSString` object, by reading data from the file named by `path`. *(deprecated)*
- [`string(withContentsOf:)`](nsstring/string(withcontentsof_)~ac1928.md) — Returns a string created by reading data from the file named by a given URL. *(deprecated)*
- [`write(toFile:atomically:)`](nsstring/write(tofile_atomically_)~b6f42a.md) — Writes the contents of the receiver to the file specified by a given path. *(deprecated)*
- [`write(to:atomically:)`](nsstring/write(to_atomically_)~8021e2.md) — Writes the contents of the receiver to the location specified by a given URL. *(deprecated)*
- [`getCharacters(_:)`](nsstring/getcharacters(__)~172357.md) — Copies all characters from the receiver into a given buffer. *(deprecated)*
- [`cString()`](nsstring/cstring().md) — Returns a representation of the receiver as a C string in the default C-string encoding. *(deprecated)*
- [`lossyCString()`](nsstring/lossycstring().md) — Returns a representation of the receiver as a C string in the default C-string encoding, possibly losing information in converting to that encoding. *(deprecated)*
- [`cStringLength()`](nsstring/cstringlength().md) — Returns the length in char-sized units of the receiver’s C-string representation in the default C-string encoding. *(deprecated)*
- [`getCString(_:)`](nsstring/getcstring(__)~e121d4.md) — Invokes [`getCString(_:maxLength:range:remaining:)`](nsstring/getcstring(__maxlength_range_remaining_)~31c2ca.md) with `NSMaximumStringLength` as the maximum length, the receiver’s entire extent as the range, and `NULL` for the remaining... *(deprecated)*
- [`getCString(_:maxLength:)`](nsstring/getcstring(__maxlength_)~161127.md) — Invokes [`getCString(_:maxLength:range:remaining:)`](nsstring/getcstring(__maxlength_range_remaining_)~31c2ca.md) with `maxLength` as the maximum length in char-sized units, the receiver’s entire extent as the range, and `NULL` for the r... *(deprecated)*
- [`getCString(_:maxLength:range:remaining:)`](nsstring/getcstring(__maxlength_range_remaining_)~31c2ca.md) — Converts the receiver’s content to the default C-string encoding and stores them in a given buffer. *(deprecated)*
- [`addingPercentEscapes(using:)`](nsstring/addingpercentescapes(using_)~388162.md) — Returns a representation of the receiver using a given encoding to determine the percent escapes necessary to convert the receiver into a legal URL string. *(deprecated)*
