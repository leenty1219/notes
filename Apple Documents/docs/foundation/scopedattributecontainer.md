---
title: "ScopedAttributeContainer"
path: /documentation/foundation/scopedattributecontainer
url: https://developer.apple.com/documentation/foundation/scopedattributecontainer
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# ScopedAttributeContainer

*Structure*

An attribute container that allows dynamic member lookup of its contents within the specified attribute scope.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@dynamicMemberLookup struct ScopedAttributeContainer<S> where S : AttributeScope
```

## Overview

Use a [`ScopedAttributeContainer`](scopedattributecontainer.md) when you need to disambiguate between attributes that exist in several attribute scopes that your app uses.

## Topics

### Accessing Attribute Keys

- [`subscript(dynamicMember:)`](scopedattributecontainer/subscript(dynamicmember_)~d46c0c.md) — Returns the value of the attribute that the specified key path indicates.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Using Defined Attributes

- [`AttributeScopes`](attributescopes.md) — Collections of attributes that system frameworks define.
- [`AttributeDynamicLookup`](attributedynamiclookup.md) — A type to support dynamic member lookup of attributes and containers.
