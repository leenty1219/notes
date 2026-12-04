---
title: "DiscontiguousAttributedSubstring"
path: /documentation/foundation/discontiguousattributedsubstring
url: https://developer.apple.com/documentation/foundation/discontiguousattributedsubstring
kind: struct
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# DiscontiguousAttributedSubstring

*Structure*

A discontiguous portion of an attributed string.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
@dynamicMemberLookup struct DiscontiguousAttributedSubstring
```

## Topics

### Instance Properties

- [`base`](discontiguousattributedsubstring/base.md) — The underlying attributed string that the discontiguous attributed substring derives from.
- [`characters`](discontiguousattributedsubstring/characters.md) — The characters of the discontiguous attributed string, as a view into the underlying string.
- [`runs`](discontiguousattributedsubstring/runs.md) — The attributed runs of the discontiguous attributed string, as a view into the underlying string.
- [`unicodeScalars`](discontiguousattributedsubstring/unicodescalars.md) — The Unicode scalars of the discontiguous attributed string, as a view into the underlying string.

### Subscripts

- [`subscript(_:)`](discontiguousattributedsubstring/subscript(__)-1bcls~d7a771.md) — Returns an attribute value that corresponds to an attributed string key.
- [`subscript(_:)`](discontiguousattributedsubstring/subscript(__)-6j670~859243.md) — Returns a discontiguous substring of this discontiguous attributed string using a range to indicate the discontiguous substring bounds.
- [`subscript(_:)`](discontiguousattributedsubstring/subscript(__)-6p2b~37045f.md) — Returns a discontiguous substring of this discontiguous attributed string using a set of ranges to indicate the discontiguous substring bounds.
- [`subscript(dynamicMember:)`](discontiguousattributedsubstring/subscript(dynamicmember_)-5i1c9~a31956.md) — Returns an attribute value that a key path indicates.
- [`subscript(dynamicMember:)`](discontiguousattributedsubstring/subscript(dynamicmember_)-89pug~0aa5b5.md) — Returns a scoped attribute container that a key path indicates.

## Relationships

### Conforms To

- [`AttributedStringAttributeMutation`](attributedstringattributemutation.md) — A protocol that defines in-place mutations for attributes in an attributed string.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
