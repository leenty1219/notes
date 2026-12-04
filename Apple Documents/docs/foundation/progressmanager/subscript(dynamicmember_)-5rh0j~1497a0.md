---
title: "subscript(dynamicMember:)"
path: /documentation/foundation/progressmanager/subscript(dynamicmember:)-5rh0j
url: https://developer.apple.com/documentation/foundation/progressmanager/subscript(dynamicmember:)-5rh0j
kind: subscript
module: Foundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# subscript(dynamicMember:)

*Instance Subscript*

Gets or sets custom string properties.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
final subscript<P>(dynamicMember key: KeyPath<ProgressManager.Properties, P.Type>) -> String? where P : ProgressManager.Property, P.Summary == [String?], P.Value == String? { get set }
```

## Parameters

- `key`: A key path to the custom string property type.

## Overview

This subscript provides read-write access to custom progress properties where the value type is `String?` and the summary type is `[String?]`. If the property has not been set, the getter returns the property’s default value.
