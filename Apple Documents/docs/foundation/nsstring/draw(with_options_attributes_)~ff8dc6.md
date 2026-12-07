---
title: "draw(with:options:attributes:)"
path: /documentation/foundation/nsstring/draw(with:options:attributes:)
url: https://developer.apple.com/documentation/foundation/nsstring/draw(with:options:attributes:)
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 27.2)"
---

# draw(with:options:attributes:)

*Instance Method*

Draws the receiver with the specified options and other display characteristics of the given attributes, within the specified rectangle in the current graphics context.

**Availability:** macOS 10.0+ (deprecated 27.2)

```swift
func draw(with rect: NSRect, options: NSString.DrawingOptions = [], attributes: [NSAttributedString.Key : Any]? = nil)
```

## Parameters

- `rect`: The rectangle in which to draw the string.
- `options`: String drawing options.
- `attributes`: A dictionary of text attributes to be applied to the string. These are the same attributes that can be applied to an `NSAttributedString` object, but in the case of `NSString` objects, the attributes apply to the entire string, rather than ranges within the string.

## Discussion

This method works in single-line, baseline rendering configuration by default. That is, the `rect` argument’s `origin` field specifies the rendering origin, and that point is interpreted as the baseline origin by default. If the string drawing option `NSStringDrawingUsesLineFragmentOrigin` is specified, `origin` is interpreted as the upper left corner of the line fragment rectangle, and the method behaves in multiline configuration.

The `size` field specifies the text container size. The `width` part of the size field specifies the maximum line fragment width if larger than `0.0`. The `height` defines the maximum size that can be occupied with text if larger than `0.0` and `NSStringDrawingUsesLineFragmentOrigin` is specified. If `NSStringDrawingUsesLineFragmentOrigin` is not specified, height is ignored and considered to be single-line rendering (`NSLineBreakByWordWrapping` and `NSLineBreakByCharWrapping` are treated as `NSLineBreakByClipping`).

You should only invoke this method when there is a current graphics context.

## See Also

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
