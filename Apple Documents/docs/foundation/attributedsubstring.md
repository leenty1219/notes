---
title: "AttributedSubstring"
path: /documentation/foundation/attributedsubstring
url: https://developer.apple.com/documentation/foundation/attributedsubstring
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AttributedSubstring

*Structure*

A portion of an attributed string.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@dynamicMemberLookup struct AttributedSubstring
```

## Overview

[`AttributedSubstring`](attributedsubstring.md) provides no-copy access to the contents of the string within the relevant range. The distinction between an [`AttributedString`](attributedstring.md) and an [`AttributedSubstring`](attributedsubstring.md) lets you distinguish between whether you’re in possession of an entire string or just a slice of it.

Because [`AttributedSubstring`](attributedsubstring.md) and [`AttributedString`](attributedstring.md) both conform to [`AttributedStringProtocol`](attributedstringprotocol.md), working with ranges of [`AttributedString`](attributedstring.md) is natural. Modifying attributes by range works the same as it does on the base string.

If you use an [`AttributedSubstring`](attributedsubstring.md) to mutate its base [`AttributedString`](attributedstring.md), you must perform your mutation inline, as the following example shows:

```swift
// Correct use of copying.
attrStr[range].link = url

// Incorrect use of AttributedString copy. Copies the referenced range of the base
// AttributedString and mutates that.
var substr = attrStr[range]
substr.link = url
```

## Topics

### Creating Attributed Substrings

- [`init()`](attributedsubstring/init().md) — Creates an empty attributed substring.

### Applying and Modifying Attributes

- [`setAttributes(_:)`](attributedsubstring/setattributes(__)~2b83be.md) — Sets the attributed substring’s attributes to those in a specified attribute container.
- [`mergeAttributes(_:mergePolicy:)`](attributedsubstring/mergeattributes(__mergepolicy_)~ef3d4d.md) — Merges the attributed string’s attributes with those in a specified attribute container.
- [`AttributedString.AttributeMergePolicy`](attributedstring/attributemergepolicy.md) — An enumeration of behaviors to apply when merging attributes.
- [`replaceAttributes(_:with:)`](attributedsubstring/replaceattributes(__with_)~e2bf46.md) — Replaces the attributed substring’s attributes with those in a specified attribute container.

### Accessing a Range

- [`subscript(_:)`](attributedsubstring/subscript(__)-96fey~99f32e.md) — Returns a substring of the attributed substring that a range indicates.

### Accessing Indices

- [Accessing Indicies Within an Attributed Substring](accessing-indicies-within-an-attributed-substring.md)

### Accessing Views into the Attributed Substring

- [`characters`](attributedsubstring/characters.md) — The characters of the attributed string, as a view into the underlying string.
- [`AttributedString.CharacterView`](attributedstring/characterview.md) — A view into the underlying storage of the attributed string, as Unicode characters.
- [`unicodeScalars`](attributedsubstring/unicodescalars.md) — The Unicode scalars of the attributed string, as a view into the underlying string.
- [`AttributedString.UnicodeScalarView`](attributedstring/unicodescalarview.md) — A view into the underlying storage of the attributed string, as Unicode scalars.
- [`runs`](attributedsubstring/runs.md) — The attributed runs of the attributed string, as a view into the underlying string.
- [`AttributedString.Runs`](attributedstring/runs-swift.struct.md) — An iterable view into segments of the attributed string, each of which indicates where a run of identical attributes begins or ends.

### Accessing the Underlying Attributed String

- [`base`](attributedsubstring/base.md) — Returns the underlying attributed string that the attributed substring derives from.

### Accessing Whole-Substring Attributes

- [`subscript(_:)`](attributedsubstring/subscript(__)-2hp64~19e749.md) — Returns an attribute value that corresponds to an attributed string key.
- [`subscript(dynamicMember:)`](attributedsubstring/subscript(dynamicmember_)-3o8o1~8920ff.md) — Returns an attribute value that a key path indicates.
- [`AttributeDynamicLookup`](attributedynamiclookup.md) — A type to support dynamic member lookup of attributes and containers.
- [`subscript(dynamicMember:)`](attributedsubstring/subscript(dynamicmember_)-548k0~b93f5a.md) — Returns a scoped attribute container that a key path indicates.
- [`ScopedAttributeContainer`](scopedattributecontainer.md) — An attribute container that allows dynamic member lookup of its contents within the specified attribute scope.

### Default Implementations

- [AttributedStringAttributeMutation Implementations](attributedsubstring/attributedstringattributemutation-implementations.md)
- [AttributedStringProtocol Implementations](attributedsubstring/attributedstringprotocol-implementations.md)

## Relationships

### Conforms To

- [`AttributedStringAttributeMutation`](attributedstringattributemutation.md) — A protocol that defines in-place mutations for attributes in an attributed string.
- [`AttributedStringProtocol`](attributedstringprotocol.md) — A protocol that provides common functionality to attributed strings and attributed substrings.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Strings with Metadata

- [`AttributedString`](attributedstring.md) — A value type for a string with associated attributes for portions of its text.
- [Attributed String Supporting Types](attributed-string-supporting-types.md) — Types that the attributed string, attributed substring, and helper types extend or conform to, for sharing common functionality.
- [`NSAttributedString`](nsattributedstring.md) — A string of text that manages data, layout, and stylistic information for ranges of characters to support rendering.
- [`NSMutableAttributedString`](nsmutableattributedstring.md) — A mutable string with associated attributes (such as visual style, hyperlinks, or accessibility data) for portions of its text.
