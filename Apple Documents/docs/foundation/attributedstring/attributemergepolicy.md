---
title: "AttributedString.AttributeMergePolicy"
path: /documentation/foundation/attributedstring/attributemergepolicy
url: https://developer.apple.com/documentation/foundation/attributedstring/attributemergepolicy
kind: enum
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AttributedString.AttributeMergePolicy

*Enumeration*

An enumeration of behaviors to apply when merging attributes.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
enum AttributeMergePolicy
```

## Overview

Use an [`AttributedString.AttributeMergePolicy`](attributemergepolicy.md) when working with methods like [`mergeAttributes(_:mergePolicy:)`](mergeattributes(__mergepolicy_)~ef3d4d.md) to indicate how to resolve conflicts between multiple sets of attributes. When a source string and a merging attribute container both contain a given attribute with different values, the merge policy determines how to resolve the conflict.

## Topics

### Merge Policies

- [`AttributedString.AttributeMergePolicy.keepCurrent`](attributemergepolicy/keepcurrent.md) — A policy to keep the string’s current attribute value when merging multiple sets of attributes.
- [`AttributedString.AttributeMergePolicy.keepNew`](attributemergepolicy/keepnew.md) — A policy to keep the newly-merged attribute value when merging multiple sets of attributes.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Applying and Modifying Attributes

- [`setAttributes(_:)`](setattributes(__)~2b83be.md) — Sets the attributed string’s attributes to those in a specified attribute container.
- [`mergeAttributes(_:mergePolicy:)`](mergeattributes(__mergepolicy_)~ef3d4d.md) — Merges the attributed string’s attributes with those in a specified attribute container.
- [`replaceAttributes(_:with:)`](replaceattributes(__with_)~e2bf46.md) — Replaces occurrences of attributes in one attribute container with those in another attribute container.
- [`AttributedStringAttributeMutation`](../attributedstringattributemutation.md) — A protocol that defines in-place mutations for attributes in an attributed string.
