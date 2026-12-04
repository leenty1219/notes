---
title: "subscript(dynamicMember:)"
path: /documentation/foundation/progressmanager/subscript(dynamicmember:)-62at9
url: https://developer.apple.com/documentation/foundation/progressmanager/subscript(dynamicmember:)-62at9
kind: subscript
module: Foundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# subscript(dynamicMember:)

*Instance Subscript*

Gets or sets custom double properties.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
final subscript<P>(dynamicMember key: KeyPath<ProgressManager.Properties, P.Type>) -> P.Value where P : ProgressManager.Property, P.Summary == Double, P.Value == Double { get set }
```

## Parameters

- `key`: A key path to the custom double property type.

## Overview

This subscript provides read-write access to custom progress properties where both the value and summary types are `Double`. If the property has not been set, the getter returns the property’s default value.
