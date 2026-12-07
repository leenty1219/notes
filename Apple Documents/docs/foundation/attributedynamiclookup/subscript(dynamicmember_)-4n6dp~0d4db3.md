---
title: "subscript(dynamicMember:)"
path: /documentation/foundation/attributedynamiclookup/subscript(dynamicmember:)-4n6dp
url: https://developer.apple.com/documentation/foundation/attributedynamiclookup/subscript(dynamicmember:)-4n6dp
kind: subscript
module: Foundation
platforms: "iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# subscript(dynamicMember:)

*Instance Subscript*

Provides dynamic member lookup for translation attributes.

**Availability:** iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
subscript<T>(dynamicMember keyPath: KeyPath<AttributeScopes.TranslationAttributes, T>) -> T where T : AttributedStringKey { get }
```

## Parameters

- `keyPath`: A key path to a property in the `TranslationAttributes` scope.

## Return Value

The attribute key type that can be used to get or set attribute values.

## Overview

This subscript enables the convenient dot-syntax access to translation attributes on [`AttributedString`](../attributedstring.md):

```swift
var text = AttributedString("Product Name")
text.skipsTranslation = true
```
