---
title: "AttributedStringAttributeMutation"
path: /documentation/foundation/attributedstringattributemutation
url: https://developer.apple.com/documentation/foundation/attributedstringattributemutation
kind: protocol
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AttributedStringAttributeMutation

*Protocol*

A protocol that defines in-place mutations for attributes in an attributed string.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
protocol AttributedStringAttributeMutation
```

## Topics

### Mutating the String’s Attributes

- [`setAttributes(_:)`](attributedstringattributemutation/setattributes(__)~2b83be.md) — Sets the attributed string’s attributes to those in a specified attribute container.
- [`mergeAttributes(_:mergePolicy:)`](attributedstringattributemutation/mergeattributes(__mergepolicy_)~ef3d4d.md) — Merges the attributed string’s attributes with those in a specified attribute container.
- [`replaceAttributes(_:with:)`](attributedstringattributemutation/replaceattributes(__with_)~e2bf46.md) — Replaces the attributed string’s attributes with those in a specified attribute container.

## Relationships

### Inherited By

- [`AttributedStringProtocol`](attributedstringprotocol.md) — A protocol that provides common functionality to attributed strings and attributed substrings.

### Conforming Types

- [`AttributedString`](attributedstring.md) — A value type for a string with associated attributes for portions of its text.
- [`AttributedSubstring`](attributedsubstring.md) — A portion of an attributed string.
- [`DiscontiguousAttributedSubstring`](discontiguousattributedsubstring.md) — A discontiguous portion of an attributed string.

## See Also

### Applying and Modifying Attributes

- [`setAttributes(_:)`](attributedstring/setattributes(__)~2b83be.md) — Sets the attributed string’s attributes to those in a specified attribute container.
- [`mergeAttributes(_:mergePolicy:)`](attributedstring/mergeattributes(__mergepolicy_)~ef3d4d.md) — Merges the attributed string’s attributes with those in a specified attribute container.
- [`AttributedString.AttributeMergePolicy`](attributedstring/attributemergepolicy.md) — An enumeration of behaviors to apply when merging attributes.
- [`replaceAttributes(_:with:)`](attributedstring/replaceattributes(__with_)~e2bf46.md) — Replaces occurrences of attributes in one attribute container with those in another attribute container.
