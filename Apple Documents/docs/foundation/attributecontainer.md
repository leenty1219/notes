---
title: "AttributeContainer"
path: /documentation/foundation/attributecontainer
url: https://developer.apple.com/documentation/foundation/attributecontainer
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AttributeContainer

*Structure*

A container for attribute keys and values.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@dynamicMemberLookup struct AttributeContainer
```

## Overview

[`AttributeContainer`](attributecontainer.md) provides a way to store attributes and their values outside of an attributed string. You use this type to initialize an instance of [`AttributedString`](attributedstring.md) with preset attributes, and to set, merge, or replace attributes in existing attributed strings.

## Topics

### Creating an Attribute Container

- [`init()`](attributecontainer/init().md) — Creates an empty attribute container.
- [`init(_:including:)`](attributecontainer/init(__including_)-2mw0o~6af128.md) — Creates an attribute container from a dictionary and an attribute scope.
- [`init(_:including:)`](attributecontainer/init(__including_)-28n0g~cc174f.md) — Creates an attribute container from a dictionary and an attribute scope that a key path identifies.
- [`init(_:)`](attributecontainer/init(__)~00a2b9.md) — Creates an attribute container from a dictionary, using default attribute scopes.

### Accessing Attributes

- [`subscript(_:)`](attributecontainer/subscript(__)~a99b68.md) — Returns the attribute that corresponds to a specified key.
- [`subscript(dynamicMember:)`](attributecontainer/subscript(dynamicmember_)-657oj~9fb488.md) — Returns the attribute that corresponds to a specified key path.
- [`subscript(dynamicMember:)`](attributecontainer/subscript(dynamicmember_)-3jcvx~0664b8.md) — Returns the attribute container that corresponds to a specified key path.
- [`subscript(dynamicMember:)`](attributecontainer/subscript(dynamicmember_)-60ps5~4f5a4a.md) — Returns a modified attribute container as part of building a chain of attributes.
- [`subscript(dynamicMember:)`](attributecontainer/subscript(dynamicmember_)-swift.type.subscript~344663.md) — Returns a modified attribute container as part of building a chain of attributes, for use as a static method.
- [`AttributedStringKey`](attributedstringkey.md) — A type that defines an attribute’s name and type.
- [`AttributeContainer.Builder`](attributecontainer/builder.md) — A type that iteratively builds attribute containers by setting attribute values.

### Modifying Attributes

- [`merge(_:mergePolicy:)`](attributecontainer/merge(__mergepolicy_)~b81cc6.md) — Merges the container’s attributes with those in another attribute container.
- [`merging(_:mergePolicy:)`](attributecontainer/merging(__mergepolicy_)~80f10d.md) — Returns an attribute container by merging the container’s attributes with those in another attribute container.
- [`AttributedString.AttributeMergePolicy`](attributedstring/attributemergepolicy.md) — An enumeration of behaviors to apply when merging attributes.

### Interoperating with Objective-C Attributes

- [`ObjectiveCConvertibleAttributedStringKey`](objectivecconvertibleattributedstringkey.md) — A protocol that defines Objective-C interoperability with an attribute key’s value type.

### Instance Methods

- [`filter(inheritedByAddedText:)`](attributecontainer/filter(inheritedbyaddedtext_)~43288a.md) — Returns a copy of the attribute container with only attributes that specify the provided inheritance behavior.
- [`filter(runBoundaries:)`](attributecontainer/filter(runboundaries_)~3e94b3.md) — Returns a copy of the attribute container with only attributes that have the provided run boundaries.

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`DecodableWithConfiguration`](decodablewithconfiguration.md) — A protocol for types that support decoding when supplied with an additional configuration type.
- [`EncodableWithConfiguration`](encodablewithconfiguration.md) — A protocol for types that support encoding when supplied with an additional configuration type.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating an Attributed String

- [`init()`](attributedstring/init().md) — Creates an empty attributed string.
- [`init(_:)`](attributedstring/init(__)-8tnoq~16c19a.md) — Creates an attributed string from an attributed substring.
- [`init(_:attributes:)`](attributedstring/init(__attributes_)-2a45h~e2f3e6.md) — Creates an attributed string from a string and an attribute container.
- [`init(_:attributes:)`](attributedstring/init(__attributes_)-8jqhp~7be17c.md) — Creates an attributed string from a substring and an attribute container.
- [`init(_:attributes:)`](attributedstring/init(__attributes_)-8l0iq~f53eb9.md) — Creates an attributed string from a character sequence and an attribute container.
