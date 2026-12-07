---
title: "sizeWithFont:forWidth:lineBreakMode:"
path: /documentation/foundation/nsstring/sizewithfont:forwidth:linebreakmode:
url: https://developer.apple.com/documentation/foundation/nsstring/sizewithfont:forwidth:linebreakmode:
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 7.0), iPadOS 2.0+ (deprecated 7.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# sizeWithFont:forWidth:lineBreakMode:

*Instance Method*

Returns the size of the string if it were to be rendered with the specified font and line attributes on a single line.

**Availability:** iOS 2.0+ (deprecated 7.0), iPadOS 2.0+ (deprecated 7.0), Mac Catalyst 13.1+ (deprecated 13.1)

```occ
- (CGSize) sizeWithFont:(UIFont *) font forWidth:(CGFloat) width lineBreakMode:(NSLineBreakMode) lineBreakMode;
```

## Parameters

- `font`: The font to use for computing the string size.
- `width`: The maximum acceptable width for the string. This value is used to calculate where line breaks would be placed.
- `lineBreakMode`: The line break options for computing the size of the string. For a list of possible values, see [`NSLineBreakMode`](../../appkit/nslinebreakmode.md).

## Return Value

The width and height of the resulting string’s bounding box. These values may be rounded up to the nearest whole number.

## Discussion

You can use this method to obtain the layout metrics you need to draw a string in your user interface. This method does not actually draw the string or alter the receiver’s text in any way.

This method returns the width and height of the string constrained to the specified width. Although it computes where line breaks would occur, this method does not actually wrap the text to additional lines. If the size of the string exceeds the given width, this method truncates the text (for layout purposes only) using the specified line break mode until it does conform to the maximum width; it then returns the size of the resulting truncated string.

## See Also

### Deprecated

- [`string(withCString:)`](string(withcstring_)~09691f.md) — Creates a new string using a given C-string. *(deprecated)*
- [`string(withCString:length:)`](string(withcstring_length_)~cab81e.md) — Returns a string containing the characters in a given C-string. *(deprecated)*
- [`string(withContentsOfFile:)`](string(withcontentsoffile_)~aee898.md) — Returns a string created by reading data from the file named by a given path. *(deprecated)*
- [`init(contentsOfFile:)`](init(contentsoffile_)~e5815b.md) — Initializes the receiver, a newly allocated `NSString` object, by reading data from the file named by `path`. *(deprecated)*
- [`string(withContentsOf:)`](string(withcontentsof_)~ac1928.md) — Returns a string created by reading data from the file named by a given URL. *(deprecated)*
- [`write(toFile:atomically:)`](write(tofile_atomically_)~b6f42a.md) — Writes the contents of the receiver to the file specified by a given path. *(deprecated)*
- [`write(to:atomically:)`](write(to_atomically_)~8021e2.md) — Writes the contents of the receiver to the location specified by a given URL. *(deprecated)*
- [`getCharacters(_:)`](getcharacters(__)~172357.md) — Copies all characters from the receiver into a given buffer. *(deprecated)*
- [`cString()`](cstring().md) — Returns a representation of the receiver as a C string in the default C-string encoding. *(deprecated)*
- [`lossyCString()`](lossycstring().md) — Returns a representation of the receiver as a C string in the default C-string encoding, possibly losing information in converting to that encoding. *(deprecated)*
- [`cStringLength()`](cstringlength().md) — Returns the length in char-sized units of the receiver’s C-string representation in the default C-string encoding. *(deprecated)*
- [`getCString(_:)`](getcstring(__)~e121d4.md) — Invokes [`getCString(_:maxLength:range:remaining:)`](getcstring(__maxlength_range_remaining_)~31c2ca.md) with `NSMaximumStringLength` as the maximum length, the receiver’s entire extent as the range, and `NULL` for the remaining range. *(deprecated)*
- [`getCString(_:maxLength:)`](getcstring(__maxlength_)~161127.md) — Invokes [`getCString(_:maxLength:range:remaining:)`](getcstring(__maxlength_range_remaining_)~31c2ca.md) with `maxLength` as the maximum length in char-sized units, the receiver’s entire extent as the range, and `NULL` for the remaining ... *(deprecated)*
- [`getCString(_:maxLength:range:remaining:)`](getcstring(__maxlength_range_remaining_)~31c2ca.md) — Converts the receiver’s content to the default C-string encoding and stores them in a given buffer. *(deprecated)*
- [`addingPercentEscapes(using:)`](addingpercentescapes(using_)~388162.md) — Returns a representation of the receiver using a given encoding to determine the percent escapes necessary to convert the receiver into a legal URL string. *(deprecated)*
