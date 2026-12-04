---
title: "NSMutableAttributedString"
path: /documentation/foundation/nsmutableattributedstring
url: https://developer.apple.com/documentation/foundation/nsmutableattributedstring
kind: class
module: Foundation
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSMutableAttributedString

*Class*

A mutable string with associated attributes (such as visual style, hyperlinks, or accessibility data) for portions of its text.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSMutableAttributedString
```

## Overview

The `NSMutableAttributedString` class declares additional methods for mutating the content of an attributed string. You can add and remove characters (raw strings) and attributes separately or together as attributed strings. See the class description for [`NSAttributedString`](nsattributedstring.md) for more information about attributed strings.

`NSMutableAttributedString` adds two primitive methods to those of `NSAttributedString`. These primitive methods provide the basis for all the other methods in its class. The primitive [`replaceCharacters(in:with:)`](nsmutableattributedstring/replacecharacters(in_with_)-6oq9r~4cd408.md) method replaces a range of characters with those from a string, leaving all attribute information outside that range intact. The primitive [`setAttributes(_:range:)`](nsmutableattributedstring/setattributes(__range_)~31dde7.md) method sets attributes and values for a given range of characters, replacing any previous attributes and values for that range.

In macOS, AppKit also uses [`NSParagraphStyle`](../appkit/nsparagraphstyle.md) and its subclass [`NSMutableParagraphStyle`](../appkit/nsmutableparagraphstyle.md) to encapsulate the paragraph or ruler attributes used by the `NSAttributedString` classes.

Note that the default font for `NSAttributedString` objects is Helvetica 12-point, which may differ from the macOS system font, so you may wish to create the string with non-default attributes suitable for your application using, for example, [`init(string:attributes:)`](nsattributedstring/init(string_attributes_)~b7bcf6.md).

> **iOS Note**
>
>  In iOS, this class is used primarily in conjunction with the Core Text framework.

`NSMutableAttributedString` is “toll-free bridged” with its Core Foundation counterpart, [`CFMutableAttributedString`](../corefoundation/cfmutableattributedstring.md). See [Toll-Free Bridging](https://developer.apple.com/library/archive/documentation/General/Conceptual/CocoaEncyclopedia/Toll-FreeBridgin/Toll-FreeBridgin.html#//apple_ref/doc/uid/TP40010810-CH2) for more information.

## Topics

### Retrieving Character Information

- [`mutableString`](nsmutableattributedstring/mutablestring.md) — The character contents of the receiver as a mutable string object.

### Changing Characters

- [`replaceCharacters(in:with:)`](nsmutableattributedstring/replacecharacters(in_with_)-6oq9r~4cd408.md) — Replaces the characters in the given range with the characters of the given string.
- [`deleteCharacters(in:)`](nsmutableattributedstring/deletecharacters(in_)~d79d0a.md) — Deletes the characters in the given range along with their associated attributes.

### Changing Attributes

- [`setAttributes(_:range:)`](nsmutableattributedstring/setattributes(__range_)~31dde7.md) — Sets the attributes for the characters in the specified range to the specified attributes.
- [`addAttribute(_:value:range:)`](nsmutableattributedstring/addattribute(__value_range_)~ed0844.md) — Adds an attribute with the given name and value to the characters in the specified range.
- [`addAttributes(_:range:)`](nsmutableattributedstring/addattributes(__range_)~fbb73e.md) — Adds the given collection of attributes to the characters in the specified range.
- [`removeAttribute(_:range:)`](nsmutableattributedstring/removeattribute(__range_)~baecd5.md) — Removes the named attribute from the characters in the specified range.
- [`applyFontTraits(_:range:)`](nsmutableattributedstring/applyfonttraits(__range_)~8c1049.md) — Applies the specified font-related attributes to characters in the string.
- [`setAlignment(_:range:)`](nsmutableattributedstring/setalignment(__range_)~40bd9e.md) — Sets the alignment characteristic of the paragraph style attribute for the specified range of text.
- [`setBaseWritingDirection(_:range:)`](nsmutableattributedstring/setbasewritingdirection(__range_)~7216e1.md) — Sets the base writing direction for the characters to the specified direction.
- [`subscriptRange(_:)`](nsmutableattributedstring/subscriptrange(__)~4f7e13.md) — Decrements the value of the superscript attribute for characters in the specified range by one.
- [`superscriptRange(_:)`](nsmutableattributedstring/superscriptrange(__)~8a626e.md) — Increments the value of the superscript attribute for characters in the specified range by one.
- [`unscriptRange(_:)`](nsmutableattributedstring/unscriptrange(__)~b28313.md) — Removes the superscript attribute from the characters in the specified range.

### Changing Characters and Attributes

- [`append(_:)`](nsmutableattributedstring/append(__)~1fd0af.md) — Adds the characters and attributes of a given attributed string to the end of the receiver.
- [`insert(_:at:)`](nsmutableattributedstring/insert(__at_)~2422c5.md) — Inserts the characters and attributes of the given attributed string into the receiver at the given index.
- [`replaceCharacters(in:with:)`](nsmutableattributedstring/replacecharacters(in_with_)-1uaw7~da30f1.md) — Replaces the characters and attributes in a given range with the characters and attributes of the given attributed string.
- [`setAttributedString(_:)`](nsmutableattributedstring/setattributedstring(__)~be2672.md) — Replaces the receiver’s entire contents with the characters and attributes of the given attributed string.

### Grouping Changes

- [`beginEditing()`](nsmutableattributedstring/beginediting().md) — Begins the buffering of changes to the string’s characters and attributes.
- [`endEditing()`](nsmutableattributedstring/endediting().md) — Ends the buffering of changes to the string’s characters and attributes.

### Updating Attachment Contents

- [`updateAttachments(fromPath:)`](nsmutableattributedstring/updateattachments(frompath_)~93e731.md) — Updates all attachments based on files contained in the RTFD file package at the specified file path.

### Fixing Attributes After Changes

- [`fixAttributes(in:)`](nsmutableattributedstring/fixattributes(in_)~4ee3c9.md) — Cleans up font, paragraph style, and attachment attributes within the given range.
- [`fixAttachmentAttribute(in:)`](nsmutableattributedstring/fixattachmentattribute(in_)~ea5449.md) — Cleans up attachment attributes in the specified range and removes all attachment attributes assigned to characters except the designated attachment character.
- [`fixFontAttribute(in:)`](nsmutableattributedstring/fixfontattribute(in_)~eaa289.md) — Fixes the font attribute in the specified range and assigns default fonts where appropriate.
- [`fixParagraphStyleAttribute(in:)`](nsmutableattributedstring/fixparagraphstyleattribute(in_)~c4e9a9.md) — Fixes the paragraph style attributes in the specified range and assigns a paragraph style to all characters in the paragraph.

### Reading Content

- [`read(from:options:documentAttributes:)`](nsmutableattributedstring/read(from_options_documentattributes_)-5mbcx~68c301.md) — Sets the contents of the attributed string using the specified data object`.`
- [`read(from:options:documentAttributes:)`](nsmutableattributedstring/read(from_options_documentattributes_)-54wth~6b917f.md) — Sets the contents of attributed string using the contents of the specified file.

### Deprecated

- [`read(from:options:documentAttributes:)`](nsmutableattributedstring/read(from_options_documentattributes_)-967j7~a1e216.md) — Sets the contents of the receiver from the specified data object`.` *(deprecated)*
- [`read(from:options:documentAttributes:)`](nsmutableattributedstring/read(from_options_documentattributes_)-85y1d~78da21.md) — Sets the contents of receiver from the file at the specified URL. *(deprecated)*
- [`read(fromFileURL:options:documentAttributes:)`](nsmutableattributedstring/read(fromfileurl_options_documentattributes_)~1b93dc.md) — Sets the contents of the receiver from the file at the given URL. *(deprecated)*

## Relationships

### Inherits From

- [`NSAttributedString`](nsattributedstring.md) — A string of text that manages data, layout, and stylistic information for ranges of characters to support rendering.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSMutableCopying`](nsmutablecopying.md) — A protocol that mutable objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Strings with Metadata

- [`AttributedString`](attributedstring.md) — A value type for a string with associated attributes for portions of its text.
- [`AttributedSubstring`](attributedsubstring.md) — A portion of an attributed string.
- [Attributed String Supporting Types](attributed-string-supporting-types.md) — Types that the attributed string, attributed substring, and helper types extend or conform to, for sharing common functionality.
- [`NSAttributedString`](nsattributedstring.md) — A string of text that manages data, layout, and stylistic information for ranges of characters to support rendering.
